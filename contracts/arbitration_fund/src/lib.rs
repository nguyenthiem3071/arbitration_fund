#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, Env, Symbol};

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Basis points denominator (100% = 10_000 bps).
const BPS_DENOM: u32 = 10_000;

/// Case status codes returned by `get_status`.
const STATUS_OPEN: u32 = 1; // Claimant opened the case; awaiting respondent collateral.
const STATUS_ACTIVE: u32 = 2; // Both parties posted collateral; evidence can be submitted.
const STATUS_DECIDED: u32 = 3; // Arbitrator issued a ruling; funds are claimable.
const STATUS_CLOSED: u32 = 4; // Both parties have claimed (or only side with a payout has).

// ---------------------------------------------------------------------------
// Persistent storage keys
// ---------------------------------------------------------------------------

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    /// Stores the full `Case` record keyed by `case_id`.
    Case(Symbol),
    /// Stores an evidence hash submitted by a party. Tuple = (case_id, party).
    Evidence(Symbol, Address),
    /// Tracks whether a party has already claimed their winnings.
    Claimed(Symbol, Address),
}

// ---------------------------------------------------------------------------
// Case record
// ---------------------------------------------------------------------------

#[derive(Clone)]
#[contracttype]
pub struct Case {
    /// Party who initiated the dispute (the plaintiff).
    pub claimant: Address,
    /// Party being sued (the defendant).
    pub respondent: Address,
    /// Neutral third party authorized to decide the dispute.
    pub arbitrator: Address,
    /// Off-chain hash describing the claim (e.g. IPFS CID of the complaint).
    pub claim_hash: BytesN<32>,
    /// Collateral amount each side must lock (symmetric stake).
    pub collateral: i128,
    /// Arbitrator's ruling expressed as basis points awarded to the claimant.
    /// 10_000 = full win for claimant, 0 = full win for respondent, in between = split.
    pub award_bps: u32,
    /// Hash of the arbitrator's written reasoning (off-chain, e.g. IPFS).
    pub reasoning_hash: BytesN<32>,
    /// Current lifecycle status (see `STATUS_*` constants).
    pub status: u32,
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

#[contract]
pub struct ArbitrationFund;

#[contractimpl]
impl ArbitrationFund {
    /// Open a new arbitration case.
    ///
    /// The `claimant` virtually locks `collateral` units and nominates an
    /// `arbitrator`. The case starts in `STATUS_OPEN` and must be matched by
    /// the respondent before evidence or rulings are accepted.
    pub fn open_case(
        env: Env,
        claimant: Address,
        respondent: Address,
        arbitrator: Address,
        case_id: Symbol,
        claim_hash: BytesN<32>,
        collateral: i128,
    ) {
        claimant.require_auth();

        if collateral <= 0 {
            panic!("collateral must be positive");
        }
        if claimant == respondent {
            panic!("claimant and respondent must differ");
        }
        if arbitrator == claimant || arbitrator == respondent {
            panic!("arbitrator must be neutral");
        }

        let key = DataKey::Case(case_id.clone());
        if env.storage().persistent().has(&key) {
            panic!("case already exists");
        }

        let case = Case {
            claimant,
            respondent,
            arbitrator,
            claim_hash,
            collateral,
            award_bps: 0,
            reasoning_hash: BytesN::from_array(&env, &[0u8; 32]),
            status: STATUS_OPEN,
        };

        env.storage().persistent().set(&key, &case);
    }

    /// Respondent posts matching collateral, moving the case to `STATUS_ACTIVE`.
    pub fn deposit_collateral(env: Env, respondent: Address, case_id: Symbol) {
        respondent.require_auth();

        let key = DataKey::Case(case_id);
        let mut case: Case = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| panic!("case not found"));

        if case.respondent != respondent {
            panic!("not the respondent of record");
        }
        if case.status != STATUS_OPEN {
            panic!("case not awaiting collateral");
        }

        case.status = STATUS_ACTIVE;
        env.storage().persistent().set(&key, &case);
    }

    /// Submit an evidence hash. Either claimant or respondent may call this
    /// while the case is `STATUS_ACTIVE`. Re-submissions overwrite the prior
    /// hash, allowing parties to update their bundle until a ruling is issued.
    pub fn submit_evidence(env: Env, party: Address, case_id: Symbol, evidence_hash: BytesN<32>) {
        party.require_auth();

        let case_key = DataKey::Case(case_id.clone());
        let case: Case = env
            .storage()
            .persistent()
            .get(&case_key)
            .unwrap_or_else(|| panic!("case not found"));

        if party != case.claimant && party != case.respondent {
            panic!("only parties may submit evidence");
        }
        if case.status != STATUS_ACTIVE {
            panic!("evidence window closed");
        }

        env.storage()
            .persistent()
            .set(&DataKey::Evidence(case_id, party), &evidence_hash);
    }

    /// Arbitrator records the decision. `award_bps` is the fraction of the
    /// combined pool (2 * collateral) awarded to the claimant, in basis points.
    /// Anything not awarded to the claimant is implicitly awarded to the
    /// respondent, supporting full wins, full losses, and partial awards.
    pub fn decide(
        env: Env,
        arbitrator: Address,
        case_id: Symbol,
        award_bps: u32,
        reasoning_hash: BytesN<32>,
    ) {
        arbitrator.require_auth();

        if award_bps > BPS_DENOM {
            panic!("award_bps cannot exceed 10_000");
        }

        let key = DataKey::Case(case_id);
        let mut case: Case = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| panic!("case not found"));

        if case.arbitrator != arbitrator {
            panic!("only the named arbitrator may decide");
        }
        if case.status != STATUS_ACTIVE {
            panic!("case not awaiting decision");
        }

        case.award_bps = award_bps;
        case.reasoning_hash = reasoning_hash;
        case.status = STATUS_DECIDED;

        env.storage().persistent().set(&key, &case);
    }

    /// Winning party (or split winner) claims their share. The contract does
    /// not move real XLM; it simply records the entitlement and marks the
    /// party as paid. Returns the symbolic payout amount.
    pub fn claim_winnings(env: Env, party: Address, case_id: Symbol) -> i128 {
        party.require_auth();

        let case_key = DataKey::Case(case_id.clone());
        let mut case: Case = env
            .storage()
            .persistent()
            .get(&case_key)
            .unwrap_or_else(|| panic!("case not found"));

        if case.status != STATUS_DECIDED && case.status != STATUS_CLOSED {
            panic!("case not yet decided");
        }
        if party != case.claimant && party != case.respondent {
            panic!("only parties may claim");
        }

        let claimed_key = DataKey::Claimed(case_id.clone(), party.clone());
        if env.storage().persistent().get::<_, bool>(&claimed_key).unwrap_or(false) {
            panic!("already claimed");
        }

        // Pool of both collaterals is split per `award_bps`.
        let pool: i128 = case.collateral * 2;
        let claimant_share: i128 = (pool * (case.award_bps as i128)) / (BPS_DENOM as i128);
        let respondent_share: i128 = pool - claimant_share;

        let payout = if party == case.claimant {
            claimant_share
        } else {
            respondent_share
        };

        if payout == 0 {
            panic!("no payout owed to this party");
        }

        env.storage().persistent().set(&claimed_key, &true);

        // If the counterparty either already claimed or is owed nothing,
        // close the case. Otherwise wait for them to claim.
        let other = if party == case.claimant {
            case.respondent.clone()
        } else {
            case.claimant.clone()
        };
        let other_share = pool - payout;
        let other_claimed: bool = env
            .storage()
            .persistent()
            .get(&DataKey::Claimed(case_id.clone(), other))
            .unwrap_or(false);
        if other_share == 0 || other_claimed {
            case.status = STATUS_CLOSED;
            env.storage().persistent().set(&case_key, &case);
        }

        payout
    }

    /// Read the lifecycle status of a case (see `STATUS_*` constants).
    pub fn get_status(env: Env, case_id: Symbol) -> u32 {
        let case: Case = env
            .storage()
            .persistent()
            .get(&DataKey::Case(case_id))
            .unwrap_or_else(|| panic!("case not found"));
        case.status
    }

    /// Fetch the full case record, useful for off-chain UIs.
    pub fn get_case(env: Env, case_id: Symbol) -> Case {
        env.storage()
            .persistent()
            .get(&DataKey::Case(case_id))
            .unwrap_or_else(|| panic!("case not found"))
    }

    /// Return the previously submitted evidence hash for a party, or panic if
    /// none was submitted.
    pub fn get_evidence(env: Env, case_id: Symbol, party: Address) -> BytesN<32> {
        env.storage()
            .persistent()
            .get(&DataKey::Evidence(case_id, party))
            .unwrap_or_else(|| panic!("no evidence submitted"))
    }
}
