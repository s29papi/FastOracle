# FastOracle Testnet deployment

## Deployment

- Network: Stellar Testnet (`Test SDF Network ; September 2015`)
- Deployed contract address: `CCX73G7VLM4H5NS7SKBMLLGTXK7ABRAPERUF6Q22TGQSKXQJNZ6E3QQ6`
- Contract explorer: https://lab.stellar.org/r/testnet/contract/CCX73G7VLM4H5NS7SKBMLLGTXK7ABRAPERUF6Q22TGQSKXQJNZ6E3QQ6
- Stellar CLI: 30.0.1
- Deployed WASM SHA-256: `a086a81ac79661763b4662bc73d3874c93fc6c253e2690077227ea76a999f3ca`
- CLI alias: `fastoracle-testnet`

## Operational identities

| Role | CLI identity | Public address |
| --- | --- | --- |
| Deployer and transaction source for deployment | `deployer` | `GDHJCUAYO64O72PZAGZXAY2SEDJ363RG73MAJKRZIYTL3PKWV2N5XZAI` |
| FastOracle asset-list administrator | `fastoracle-admin` | `GDVGE6MPJVT7XN4ILSTT4FFRWB53ELPOPFSQTIP4CYIYLQW6RODX2UD6` |

The contract was initialized with `fastoracle-admin`. That address is the only account authorized by this contract to approve or revoke escrow token contract addresses. The deployer submitted the WASM upload and contract deployment; it is not the contract admin.

## Approved escrow assets

The contract's `is_asset_allowed` view was checked on Testnet after setup; it returned `true` for all three entries.

| Asset | Testnet SAC contract |
| --- | --- |
| XLM | `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC` |
| Circle USDC | `CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA` |
| Circle EURC | `CCUUDM434BMZMYWYDITHFXHDMIVTGGD6T2I5UKNX5BSLXLW7HVR4MCGZ` |

These are Testnet addresses; use the Mainnet SAC addresses and a separate deployment before any Mainnet integration.

## Setup transactions

- WASM upload: https://stellar.expert/explorer/testnet/tx/5f6556548320f96bcc2acf62a0b6d6a80766980c92483568060d4389d72b89c3
- Contract deployment: https://stellar.expert/explorer/testnet/tx/e91c30dab4b04849cc635073b6636d3f96dbc72ee8521ab6bfebb1fe979b92b0
- Initialize admin: https://stellar.expert/explorer/testnet/tx/150030bc1f267ad359b9d94ac662e6ad6edeadd8d21c0a9df16c14b078f38f25
- Approve XLM: https://stellar.expert/explorer/testnet/tx/670f154ac487ec62a299aa4ee82b926b65ae55b9c402bf558296e0f76bb56c7b
- Approve USDC: https://stellar.expert/explorer/testnet/tx/663505185df0860620e7b35998effb546d6c3ec872a2f2e1666075cee3095249
- Approve EURC: https://stellar.expert/explorer/testnet/tx/d055e139774c9c7e3d1b16c2433252bd3cc6edd1e61c78cb1a14566768edef6d

## Previous CondiDex target deployment (legacy)

- Deployed contract address: `CBIZCG26WFTWCVJOTIYXJ3T5IWL6ECT3XFSBLDCK4FQXJPWFLT3N5BTM`
- Contract explorer: https://lab.stellar.org/r/testnet/contract/CBIZCG26WFTWCVJOTIYXJ3T5IWL6ECT3XFSBLDCK4FQXJPWFLT3N5BTM
- CLI alias: `condidex-testnet`
- Deployed WASM SHA-256: `1dc33bb19f7f21b49cbe42d74ed618b3a655fb2a7e7fec60fd841155d64831f9`
- Admin: `fastoracle-admin` (`GDVGE6MPJVT7XN4ILSTT4FFRWB53ELPOPFSQTIP4CYIYLQW6RODX2UD6`)
- Configured asset: native XLM SAC
- Configured recipient: `requester` (`GAWLT7FHDB5PPJ3RJ27GU5SN2O2A6YTL3BK6FJUPXJ6ACOYDQJLEBCDP`)
- WASM upload: https://stellar.expert/explorer/testnet/tx/fc28d0464c3fcc463952e7c81e66a91e1895d06cb716aac83cd3317ea2cf6287
- Contract deployment: https://stellar.expert/explorer/testnet/tx/475f781e9297e8a184ef8b7064b022594efe96faed6547ca6b7a75378dba4075
- Initialize: https://stellar.expert/explorer/testnet/tx/27bf9c7361fcf950196480690a3feeaeb02e424a1e5dc62ea283c83cd60a4844

This legacy `execute` transfers the requested execution capital in the configured token from the solver to the configured recipient, then emits `CondiDexExecution`. The request payload is recorded in that event. This is a minimal target-interface smoke implementation; it does not perform a DEX swap.

This legacy CondiDex predates the FastOracle caller guard. The paired deployment below initializes the current CondiDex WASM with four arguments: admin, the exact FastOracle contract address, asset, and recipient. Its `execute` entrypoint checks `require_fastoracle` before solver authorization or transferring funds. The legacy address above remains unguarded; do not use it as a protected target.

### Paired FastOracle and CondiDex deployment

Use [`scripts/deploy-testnet.sh`](scripts/deploy-testnet.sh) so CondiDex is always initialized with the FastOracle address from the same deployment run. The script builds both contracts, deploys FastOracle, initializes it and approves the requested escrow assets, then reads the allowlist back from Testnet. Only after those on-chain calls succeed does it deploy CondiDex and initialize it with the FastOracle alias, target token, and recipient. Stellar CLI aliases are created per run and printed at the end.

Example for XLM execution with XLM, USDC, and EURC escrow enabled:

```bash
STELLAR_CLI=/path/to/stellar \
  Contracts/scripts/deploy-testnet.sh \
  --target-asset CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
  --recipient GAWLT7FHDB5PPJ3RJ27GU5SN2O2A6YTL3BK6FJUPXJ6ACOYDQJLEBCDP \
  --allow-asset CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA \
  --allow-asset CCUUDM434BMZMYWYDITHFXHDMIVTGGD6T2I5UKNX5BSLXLW7HVR4MCGZ
```

The XLM target asset is allowlisted automatically. The command uses the local Stellar CLI identities `deployer` and `fastoracle-admin` by default. It does not deploy from a key embedded in the script.

## Request and escrow smoke test

- Request ID: `0`
- Request transaction: https://stellar.expert/explorer/testnet/tx/e97d072e4da4a45c51a3e48855704c7dd6ed95c995d11a76271416d434ffc1fc
- Requester: `requester` (`GAWLT7FHDB5PPJ3RJ27GU5SN2O2A6YTL3BK6FJUPXJ6ACOYDQJLEBCDP`)
- Escrow asset: native XLM SAC (`CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`)
- Escrow: `100000` stroops = `0.01 XLM`
- Solver execution capital: `10000` stroops = `0.001 XLM`
- Maximum solver fee: `10000` stroops = `0.001 XLM`
- Adjudicator: `GD7CZE4LD5QIMCSBPRPKTDD67CKAH7PRVFYDSPKODVKNBRMCTWNM22LE`
- Status observed immediately after creation: `Open`; after expiry refund: `Settled`
- XLM SAC balance observed for the FastOracle contract: `100000` stroops after creation, `0` after refund
- Deadline: `2027-01-01 06:07:23 UTC`
- Expired refund transaction: https://stellar.expert/explorer/testnet/tx/f137e301368d10339ed5382bbc9b22cd595f26cc0ba0e49c7b2357c6acfb202f

This verified request creation, the public request event, the XLM escrow transfer, and the expired-request refund. The target is the FastOracle contract itself as a smoke-test placeholder; it has no `execute` method, so this request was not fillable. When the solver checked it, the deadline had passed, so no fill transaction was submitted. The requester recovered the full `0.01 XLM` escrow.

## Two-hour placeholder request

- Request ID: `1`
- Request transaction: https://stellar.expert/explorer/testnet/tx/e2d0b1e4d1e4e7ccaab2716e8515078b7c0af8f7938cd5d3d8ac1d5f3001eccc
- Requester: `requester` (`GAWLT7FHDB5PPJ3RJ27GU5SN2O2A6YTL3BK6FJUPXJ6ACOYDQJLEBCDP`)
- Escrow: `100000` stroops = `0.01 XLM`
- Execution capital: `10000` stroops = `0.001 XLM`
- Maximum solver fee: `10000` stroops = `0.001 XLM`
- Deadline: `2027-01-01 08:25:53 UTC` (two hours after the latest Testnet ledger time at submission)
- Status and escrow balance were read back on-chain: `Open`, `100000` stroops held by FastOracle
- Target: FastOracle contract placeholder; no `execute` method is deployed, so this request is discoverable but cannot be filled yet

## Two-hour CondiDex request and solver fill

- Request ID: `2`
- Request transaction: https://stellar.expert/explorer/testnet/tx/139d02211cc87713cad1aaa64a962666e883ae5e4616790aaca900d8b8721b6b
- Target: CondiDex (`CBIZCG26WFTWCVJOTIYXJ3T5IWL6ECT3XFSBLDCK4FQXJPWFLT3N5BTM`)
- Requester: `requester` (`GAWLT7FHDB5PPJ3RJ27GU5SN2O2A6YTL3BK6FJUPXJ6ACOYDQJLEBCDP`)
- Escrow: `100000` stroops = `0.01 XLM`
- Solver execution capital: `10000` stroops = `0.001 XLM`
- Maximum solver fee: `10000` stroops = `0.001 XLM`
- Deadline: `2027-01-01 08:53:18 UTC` (two hours after the latest Testnet ledger time at submission)
- Status checked on-chain after fill: `Pending`; after adjudicator settlement: `Settled`
- Solver: `GDQDWG2OXVWHCIJFMPCJMBHV7XGZCOGHNY5EEBYAMCX5U2HOIVULKK3B`
- Solver fill transaction: https://stellar.expert/explorer/testnet/tx/1c9f5550ac6b4b0a08c6c032850755517d25027bcaebfc7ee8de092d3c081805
- CondiDex transferred `10000` stroops (`0.001 XLM`) from solver to requester. The FastOracle escrow stayed locked until the adjudicator settled the request.
- Condition/evidence are simulated smoke-test data; no real-world condition source or evidence verification was used.
- Adjudicator settlement transaction: https://stellar.expert/explorer/testnet/tx/5304917a75a6e00f37eec524e70d88b41db61b4da6aafae9e1663f0ad9b62b73
- Settlement: accepted, `10000` stroops (`0.001 XLM`) solver fee, `review_period = 0` for this smoke test
- Final status: `Settled`; solver received `20000` stroops (`0.002 XLM` total reimbursement plus fee), requester received `80000` stroops (`0.008 XLM`) escrow remainder
- FastOracle XLM balance after settlement: `100000` stroops, belonging to still-open request `1`

## Still needed for a full request flow

Define the off-chain condition/evidence process and decide the review-period rule. Currently, `settle` receives the review period as a call argument, so the adjudicator can choose it when settling. Requesters also need the escrow token balance—and a trustline for USDC or EURC.

Each request must name its adjudicator address. The `adjudicator` CLI identity can submit the authenticated `settle` call after the review period. Request `2` was accepted with a zero-second review period for this smoke test; production must define a review-period and evidence policy. All participating accounts need XLM for transaction fees. Request `1` still targets FastOracle instead of CondiDex and remains open until its deadline; its requester can reclaim that escrow after expiry.

## Paired deployment and complete requester-to-adjudicator flow

The paired deployment script built both current production WASM files, deployed FastOracle, initialized it and approved XLM, USDC, and EURC, then deployed CondiDex and initialized it with the new FastOracle address.

### Contracts

- FastOracle address: `CCXC4Y2OW2B4J5UNBLR4S5LUAR3VPGCOX3NLRBKPHUQONKBZRPY5HHIS` ([explorer](https://lab.stellar.org/r/testnet/contract/CCXC4Y2OW2B4J5UNBLR4S5LUAR3VPGCOX3NLRBKPHUQONKBZRPY5HHIS))
- FastOracle alias: `fastoracle-testnet-20270101082411`
- FastOracle WASM SHA-256: `1c52b1126a55725feae4491b3602771e23fd93a7c4a8e2a78d336c9e7c6749ba`
- CondiDex address: `CALS2XFS7ZXSOYICQD2LZE7DN6O2WXWIS2MFZQ5F6QASYREDFFO5X74K` ([explorer](https://lab.stellar.org/r/testnet/contract/CALS2XFS7ZXSOYICQD2LZE7DN6O2WXWIS2MFZQ5F6QASYREDFFO5X74K))
- CondiDex alias: `condidex-testnet-20270101082411`
- CondiDex WASM SHA-256: `a8a5d0b49282d5581cefefd980bf1c9ded66acb0cd6c6dcd9a45e4c393e84830`
- CondiDex was initialized with the FastOracle address above, native XLM SAC (`CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`), and requester recipient (`GAWLT7FHDB5PPJ3RJ27GU5SN2O2A6YTL3BK6FJUPXJ6ACOYDQJLEBCDP`).
- FastOracle deployment: https://stellar.expert/explorer/testnet/tx/ed557e4b582e1fbb617cb42aba50e8d5102a5ea549bddefb140b1f2eb9bc17f0
- FastOracle initialization: https://stellar.expert/explorer/testnet/tx/229bc3cb93dee3b825051a54f2f33c450bdd4bad13d216eab209cb588b401dab
- CondiDex deployment: https://stellar.expert/explorer/testnet/tx/f6b856fd897a7ae2a160ea320e9a5abbba5a951f290dc1e863746f6a8c58cf06
- CondiDex initialization: https://stellar.expert/explorer/testnet/tx/9d4f3016aa47f327d3faf6b73783557561af086d11c7c12b9e24405637dc4320

### Request `0`

- Requester: `requester`; XLM escrow: `100000` stroops (`0.01 XLM`)
- Target: the paired CondiDex above; execution capital: `10000` stroops (`0.001 XLM`)
- Solver: `solver`; maximum fee: `10000` stroops (`0.001 XLM`)
- Adjudicator: `adjudicator`
- Condition and evidence were clearly simulated demo values (`demo-met`, `demo-evidence`); no outside evidence source was used.
- Request transaction: https://stellar.expert/explorer/testnet/tx/ea9bcccad3ec47807d6f2ee55af433a829ec9eca2d4471d3af3ef3a2b262f462
- Solver fill transaction: https://stellar.expert/explorer/testnet/tx/c6bb833190d83e4092e2f267a4e7192b61e0a049279596e5f6280de00dcd380e
- The fill called FastOracle, which synchronously called CondiDex. CondiDex transferred `10000` stroops from the solver to requester and emitted `CondiDexExecution`; FastOracle stored the returned recipient and amount and emitted `ExecutionFilled`. Request status was read back as `Pending`.
- Adjudicator settlement transaction: https://stellar.expert/explorer/testnet/tx/c54f6ceada79b369904f085f15ef35ab108c12061df5e20befe6083e340770de
- The adjudicator accepted with `review_period = 0` and a `10000` stroop solver fee. Settlement paid the solver `20000` stroops (capital reimbursement plus fee) and returned `80000` stroops to requester. Final request status was read back as `Settled`; FastOracle's XLM balance was `0`.
- A direct wallet call to CondiDex `execute` was rejected during transaction simulation because the wallet could not authorize the configured FastOracle contract address. No direct-call transaction was submitted.

This demonstrates the complete on-chain accounting path, including the target caller restriction. It does not validate real-world conditions, evidence, arbitration judgment, or a production review-period policy.
