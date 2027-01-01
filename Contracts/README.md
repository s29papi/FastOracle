# FastOracle conditional execution contract

This Soroban contract implements the request and solver-fill loop:

1. A requester escrows a Stellar token amount and publishes a `ConditionalExecutionRequested` event.
2. Solvers read the condition and payload from the event and evaluate the condition off-chain.
3. A solver calls `fill`; the target contract executes with the solver's authorization and capital.
4. After the review period, the stored adjudicator accepts or rejects the fill. Acceptance reimburses the solver plus the fee and returns unused escrow; rejection returns escrow to the requester. If nobody fills before the deadline, the requester can reclaim the escrow.

The condition is opaque bytes, so this contract does not interpret real-world evidence. The target must implement the `execute(solver, execution_capital, payload)` interface. The test uses a local target and mock authorization to demonstrate token movement and accounting.

The current Stellar Testnet deployment, public operational addresses, admin assignment, approved token addresses, and setup transactions are documented in [`testnet-deployment.md`](testnet-deployment.md).

The Rust implementation is split by responsibility: `lib.rs` holds the Soroban contract and public entrypoints; `assets.rs` manages the allowlist; `requests.rs` creates and reads requests; `execution.rs` performs solver fills; `settlement.rs` handles payouts and expired refunds; `types.rs`, `events.rs`, and `error.rs` define the shared contract interface.

Escrow uses Soroban's `token::Client` interface for both Stellar Asset Contracts (including native XLM) and compatible SEP-41 token contracts. `initialize` sets the allowlist administrator; `set_asset_allowed` approves or revokes an exact contract address. Requests using any other token address are rejected. The initial verified Testnet addresses are in [`testnet-assets.toml`](testnet-assets.toml): native XLM, Circle USDC, and Circle EURC. Token IDs are network-specific; the Testnet entries must not be reused for Mainnet.

Circle publishes the Testnet USDC issuer and SAC address in its Stellar documentation. Circle's EURC page links the Stellar Testnet EURC asset to its SAC contract. The XLM SAC ID is derived by Stellar CLI for the Testnet network.

Run the local integration test with `cargo test --manifest-path Contracts/Cargo.toml`. Build the production WASM with Stellar CLI 30.0.1 or later using `stellar contract build --manifest-path Contracts/Cargo.toml`.
