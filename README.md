# arbitration_fund

## Project Title
arbitration_fund

## Project Description
`arbitration_fund` is a Soroban-based on-chain dispute resolution escrow for the legal domain. Two parties to a commercial or contractual dispute each lock a symmetric collateral into a case, submit cryptographic hashes of their evidence bundles, and authorize a neutral arbitrator to issue a binding ruling. The contract supports total wins as well as partial awards (expressed in basis points), so an arbitrator can reflect nuanced findings rather than forcing a winner-takes-all outcome. Because the entire workflow — case opening, evidence anchoring, ruling, and payout entitlement — lives on the Stellar ledger, every step is timestamped, tamper-evident, and verifiable by counsel, auditors, or appellate reviewers.

## Project Vision
We envision `arbitration_fund` as the settlement layer for fast, low-cost, cross-border private arbitration — particularly for freelance, SME, and DAO disputes where traditional courts are too slow or too expensive to be practical. By anchoring the procedural record on Stellar and using symmetric collateral as a credible commitment, both sides have a strong economic incentive to participate honestly and accept the outcome. Long-term, the contract is intended to integrate with accredited arbitration bodies, decentralized juror pools, and standardized evidence registries so that a ruling produced here can be recognized under frameworks such as the New York Convention or used as the on-chain enforcement leg of an off-chain arbitral award.

## Key Features
- **Symmetric collateral locking** — both claimant and respondent stake the same amount, eliminating asymmetric pressure to settle.
- **Hash-anchored claim and evidence** — only 32-byte hashes (e.g. IPFS CIDs) are stored on-chain, keeping sensitive case material confidential while still tamper-evident.
- **Designated neutral arbitrator** — the case names an arbitrator at open time, and only that exact address can call `decide`, enforced via `require_auth()`.
- **Partial awards in basis points** — `award_bps` ranges from 0 (full win for respondent) to 10_000 (full win for claimant), enabling proportional rulings.
- **Deterministic claim flow** — winners (and partial winners) call `claim_winnings` to record their entitlement; double-claims are blocked and the case auto-closes once both sides have collected.
- **Auditable lifecycle** — `get_status`, `get_case`, and `get_evidence` expose the full procedural history to any off-chain observer.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** legal dApp — see `contracts/arbitration_fund/src/lib.rs` for the full arbitration_fund business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `<CBFWRRE7FTIW4MRL6YOPUULDVN2AU43UEGJGPAQC4ANR63CAK4JEYKVB>`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/2613ccb426585265c58995bb8f571d507389d79c5b7b2bb4c7a32ea1e4fe71b5>`
- **Screenshot of deployed contract on Stellar Expert:**
  `_(https://prnt.sc/D60Ud1maOrEw)_`


## Future Scope
- **Multi-arbitrator panels** with weighted-vote rulings for higher-value disputes.
- **Real asset settlement** by integrating a Stellar Asset Contract (SAC) so collateral and payouts move actual XLM or USDC instead of symbolic units.
- **Time-boxed evidence and ruling windows** with automatic forfeiture if the respondent never posts collateral or the arbitrator never rules.
- **Appeal mechanism** that escrows an additional bond and elevates the case to a senior arbitrator or DAO jury pool.
- **Reputation and fee model** for arbitrators, including slashing for proven misconduct and a small protocol fee captured from each closed case.
- **Frontend portal** integrated with Freighter for case filing, evidence upload to IPFS, and one-click claim of winnings.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `arbitration_fund` (legal)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
