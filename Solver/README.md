# FastOracle Solver

TypeScript project for the off-chain FastOracle solver. Contract bindings are generated from the deployed Testnet FastOracle contract and expose its current Soroban interface as typed TypeScript methods.

The solver’s network addresses are tracked in [`src/network-config.ts`](src/network-config.ts): FastOracle Testnet is `CBVAX6JWQXT3KZ5VEPPSQZQCVE3RYZIEVUHCUSUTSSCNUGU5HK22EAQE`, and the configured CondiDex target is `CCYLAAOHXLDJYOZNGTQLTZSLCCY6HBYKTGIYODMR2EGJ4XKSQDMZLPC7`. The worker and Testnet smoke command both read this config. After it successfully deploys and initializes both contracts, [`Contracts/scripts/deploy-testnet.sh`](../Contracts/scripts/deploy-testnet.sh) reads their IDs from the Stellar CLI aliases and atomically rewrites this config with the new FastOracle ID and CondiDex target ID.

## Run the API server and event listener

```bash
npm install
npm run dev
```

The server binds to `0.0.0.0` and port `8080` by default (`HOST` and `PORT` can override these values). It polls Soroban RPC for FastOracle `ConditionalExecutionRequested` events, reads each request from the contract, and exposes:

- `GET /health` returns the server health.
- `GET /api/v1` returns service metadata.
- `GET /api/v1/solver/status` reports listener and fill configuration, event poll time, and counters. It never returns secret material.

The event listener defaults to the deployed FastOracle Testnet contract and replays the latest 10,000 ledgers when it starts (about 14 hours at the current ledger cadence). Requests already filled, settled, expired, or targeting a contract outside the allowlist are skipped. Set `SOLVER_ALLOWED_TARGETS` to a comma-separated list of target contract IDs before enabling fills. Increase `SOLVER_EVENT_LOOKBACK_LEDGERS` for longer request deadlines. The RPC event cursor is in memory, so after restart the worker relies on this configured replay window.

### Condition evaluation and filling

The contract stores condition bytes but does not define how a solver proves arbitrary real-world conditions. The worker therefore defaults to `SOLVER_CONDITION_MODE=disabled` and `SOLVER_ENABLE_FILL=false`. It will discover requests but will not interpret free-form conditions or submit fills.

For the accounting demo only, `SOLVER_CONDITION_MODE=demo-v1` accepts condition bytes containing JSON in this shape:

```json
{"schema":"fastoracle.demo.condition.v1","met":true,"evidence":"demo evidence"}
```

When explicitly enabled with `SOLVER_ENABLE_FILL=true`, the worker checks that the target is allowlisted, the request is still open and before its deadline, and the solver's escrow-token balance covers `execution_capital`. It hashes the demo evidence with SHA-256, simulates the typed `fill` call, signs it with `SOLVER_SECRET_KEY`, and waits for the transaction result. This demo condition is requester-supplied simulation data, not an external verification mechanism.

The worker passes the request's full `execution_capital` to `fill`. FastOracle synchronously calls the allowlisted target's `execute`; the target transfers that amount from the solver. FastOracle settlement later reimburses it on acceptance and applies the adjudicator's solver fee from the separate fee pool.

Useful settings:

| Variable | Default | Purpose |
| --- | --- | --- |
| `SOLVER_LISTENER_ENABLED` | `true` | Start or disable event polling. |
| `SOLVER_ALLOWED_TARGETS` | empty | Comma-separated contract IDs the solver may call through `fill`. |
| `SOLVER_CONDITION_MODE` | `disabled` | `disabled` or the explicit `demo-v1` adapter. |
| `SOLVER_ENABLE_FILL` | `false` | Require `true` before signing or submitting fills. |
| `SOLVER_EVENT_LOOKBACK_LEDGERS` | `10000` | Recent ledger range replayed after process startup. |
| `SOLVER_POLL_MS` | `4000` | Event polling and pending request check interval. |
| `STELLAR_RPC_URL` | Stellar Testnet RPC | Soroban RPC endpoint. |

`npm run dev` builds and starts the project for local development. `npm start` starts the already compiled server, which is the Cloud Run runtime command. `npm run build` compiles the bindings and server.

## Test the bindings against Testnet

Requires Node.js and npm. No private key is needed for the read-only smoke call.

```bash
npm install
npm run check:testnet
```

The smoke call invokes `is_asset_allowed` for the XLM Stellar Asset Contract (SAC) through Soroban RPC. It should return `true`. This checks the generated contract binding, TypeScript compilation, RPC connection, and live contract response. It does not submit a transaction.

To use another RPC endpoint, set `STELLAR_RPC_URL` before running `npm run check:testnet`.

## Cloud Run secret

The Testnet solver signing key is stored in Google Secret Manager as `fastoracle-solver-stellar-testnet-key` (version 2 is enabled; the initial newline-terminated version is disabled). The dedicated runtime identity `fastoracle-solver-runtime@bot-infrastructure-517015.iam.gserviceaccount.com` has access to that secret. Cloud Run exposes it to the process as `SOLVER_SECRET_KEY`; the worker reads it only when constructing the signer and never logs its value.

From this directory, the deployment command is:

```bash
gcloud run deploy fastoracle-solver \
  --source=. \
  --region=us-central1 \
  --project=bot-infrastructure-517015 \
  --service-account=fastoracle-solver-runtime@bot-infrastructure-517015.iam.gserviceaccount.com \
  --update-secrets=SOLVER_SECRET_KEY=fastoracle-solver-stellar-testnet-key:latest \
  --set-env-vars=SOLVER_ALLOWED_TARGETS=CCYLAAOHXLDJYOZNGTQLTZSLCCY6HBYKTGIYODMR2EGJ4XKSQDMZLPC7 \
  --min=1 \
  --max=1 \
  --no-cpu-throttling \
  --allow-unauthenticated \
  --quiet
```

The command keeps one service instance available with CPU allocated for event polling when no HTTP requests are arriving. As written, it leaves condition evaluation and fill submission disabled until an explicit condition policy is selected.

For the simulated accounting demo only, replace the `--set-env-vars` line with this one to opt into the `demo-v1` adapter and fill submission:

```bash
--set-env-vars=SOLVER_ALLOWED_TARGETS=CCYLAAOHXLDJYOZNGTQLTZSLCCY6HBYKTGIYODMR2EGJ4XKSQDMZLPC7,SOLVER_CONDITION_MODE=demo-v1,SOLVER_ENABLE_FILL=true
```

That mode accepts only the documented demo JSON condition. It must not be treated as verification of an external event; a real condition verifier still needs to be implemented and configured before production execution.

### Live Cloud Run Testnet run (2027-01-01)

- Service: `fastoracle-solver`, revision `fastoracle-solver-00002-t42` ([API](https://fastoracle-solver-165904944891.us-central1.run.app/api/v1/solver/status))
- Region: `us-central1`; runtime account: `fastoracle-solver-runtime@bot-infrastructure-517015.iam.gserviceaccount.com`
- Secret source: `fastoracle-solver-stellar-testnet-key:latest`; the key value is not stored in this repository
- FastOracle: `CBVAX6JWQXT3KZ5VEPPSQZQCVE3RYZIEVUHCUSUTSSCNUGU5HK22EAQE`
- Allowed target: CondiDex `CCYLAAOHXLDJYOZNGTQLTZSLCCY6HBYKTGIYODMR2EGJ4XKSQDMZLPC7`
- Runtime mode: `demo-v1`, fill enabled; the status endpoint reported the signer configured and one fill submitted

The requester posted CondiDex order `2`, which registered FastOracle request `4` in the same transaction. The Cloud Run solver discovered and filled it; no solver fill was submitted manually.

- Requester order / FastOracle discovery: [transaction](https://stellar.expert/explorer/testnet/tx/20beb7db75e49d311ca916066d248f9bcc4963d7397e8a46677abba33659e75e)
- Solver fill by Cloud Run: [transaction](https://stellar.expert/explorer/testnet/tx/93eef45bae090f7fb7ed04b1f89eccba0ec4ee1e24fef17e77e1378622665cd0)
- Adjudicator acceptance: [transaction](https://stellar.expert/explorer/testnet/tx/afd525defd14dd0108ce9654c187f64195f09351b9f9ddbaeabc3756403400d7)
- CondiDex finalization: [transaction](https://stellar.expert/explorer/testnet/tx/d6f9f9500544255f4cffa3da8d378899ebbe55a5a3fde5971cb2eb56ca526199)
- Final readback: FastOracle request `Settled`, accepted, `amount_spent = 100`, `settled_solver_fee = 4`; CondiDex order `finalized = true`

Accounting: the requester paid `100` XLM stroops of order backing, `2` USDC stroops for CondiDex, and `10` USDC stroops to FastOracle. The solver fronted all `100` XLM stroops, received the full `100` stroops back after acceptance, and received `4` USDC stroops from the fee pool. FastOracle sent the remaining `6` USDC stroops to its configured fee recipient. CondiDex retained its separate `2` USDC stroops. The adjudicator accepted with `review_period = 0`.

The condition and evidence were demo JSON supplied in the request. This run verifies event discovery, demo parsing, target allowlisting, token-balance checking, signed fill submission, settlement accounting, and finalization. It does not verify a real-world condition.

## Regenerate bindings

From the FastOracle repository root:

```bash
stellar contract bindings typescript \
  --contract-id CBVAX6JWQXT3KZ5VEPPSQZQCVE3RYZIEVUHCUSUTSSCNUGU5HK22EAQE \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase 'Test SDF Network ; September 2015' \
  --output-dir Solver/bindings --overwrite
```

After regeneration, restore the package name and dependency versions in `bindings/package.json` if the CLI overwrites them.
