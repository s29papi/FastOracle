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

This legacy CondiDex predates the FastOracle caller guard. The older paired deployment below initialized CondiDex with four arguments. The current source adds a distinct USDC fee-asset configuration; the revised source has not been deployed to the documented Testnet address. Its `execute` entrypoint checks `require_fastoracle` before solver authorization or transferring funds. The legacy address above remains unguarded; do not use it as a protected target.

### Paired FastOracle and CondiDex deployment

Use [`scripts/deploy-testnet.sh`](scripts/deploy-testnet.sh) so CondiDex is always initialized with the FastOracle address from the same deployment run. The script builds both contracts, deploys FastOracle, initializes it and approves the requested escrow assets, then reads the allowlist back from Testnet. Only after those on-chain calls succeed does it deploy CondiDex, initialize it with the FastOracle alias, target token, USDC fee token, and recipient, then initialize CondiDex. The new contract no longer requires a per-caller allowlist. Stellar CLI aliases are created per run and printed at the end.

Example for XLM execution with XLM, USDC, and EURC escrow enabled:

```bash
STELLAR_CLI=/path/to/stellar \
  Contracts/scripts/deploy-testnet.sh \
  --target-asset CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
  --fee-asset CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA \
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

## Historical two-step CondiDex funding flow (superseded)

This historical source version required a second admin funding call after `create_order`. The current version removes that call: the requester’s single `create_order` call causes CondiDex to transfer the order amount and FastOracle fee, then register the FastOracle request atomically. There is no per-order admin action in the current flow.

The local CondiDex flow collects the order principal and two separate USDC fees when the requester opens an order:

- `create_order` takes the condition, deadline, payload, order amount, CondiDex fee in USDC, and FastOracle fee in USDC. The values are ordinary call arguments authorized by the requester’s transaction. There is no separate signed fee payload and no HTTP quote client yet.
- The CondiDex admin made a second funding call. CondiDex transfers the order amount in its configured trade asset to FastOracle, and transfers the FastOracle fee in USDC separately. FastOracle creates a funded request with the trade amount as principal escrow and tracks the USDC fee as a separate reserved token balance.
- FastOracle owns condition settlement. On acceptance it pays the solver’s reimbursement and fee from the trade escrow, transfers the FastOracle USDC fee to the configured FastOracle fee recipient, and returns unused trade escrow to CondiDex. On rejection or expiry it returns both the trade escrow and the FastOracle fee to CondiDex.
- Anyone can call `finalize_order` after settlement. CondiDex returns unused trade principal to the requester and, on rejection or expiry, returns the unspent FastOracle fee. The separately collected CondiDex fee remains with CondiDex.

The integration test covers accepted, rejected, and expired paths, including separate trade and USDC tokens, upfront requester debits, FastOracle escrow backing, solver reimbursement, fee routing, and refunds. The latest one-call implementation and positive-fee Testnet run are recorded below.

The fee amounts are arbitrary prototype inputs. Solver quote aggregation, mean or median reference pricing, and lowest-fee execution selection are future FastOracle client work. The order amount is escrow backing; the separately configured execution capital is what the target transfers from the solver during `fill`. On accepted settlement, the solver receives execution capital plus the adjudicator-selected fee, while the unused order amount returns to the requester.

The current mock CondiDex does not perform a swap. Its order amount is the trade-token amount supplied when the order is posted; a production DEX implementation must enforce its swap and slippage rules.

The WASM hashes recorded in the earlier deployment notes predate this local fee-flow revision and do not identify the current source build.


## Updated CondiDex fee-flow deployment (2027-01-01)

This deployment contains the explicit upfront USDC fee arguments. The requester supplies separate CondiDex and FastOracle fee amounts in `create_order`; there is no signed fee payload or HTTP quote client.

- Stellar CLI: `30.1.0`
- FastOracle address: `CAY7IVX6XUTH2T3PUVPUMTEALGOOORBCWIRQ4TVDK4EJPBPV3BHTAYKF` ([explorer](https://lab.stellar.org/r/testnet/contract/CAY7IVX6XUTH2T3PUVPUMTEALGOOORBCWIRQ4TVDK4EJPBPV3BHTAYKF))
- FastOracle alias: `fastoracle-testnet-20270101101521`
- FastOracle WASM hash: `980f95d58d6c15d6c73c86297cec98400483b9a77a264287ebdde7b4fd38521a`
- CondiDex address: `CAO4FTXUTVZNDIQVDLYY4YK3HOJXRSZDPDV4NVC735DKY2TRUWZH6T4V` ([explorer](https://lab.stellar.org/r/testnet/contract/CAO4FTXUTVZNDIQVDLYY4YK3HOJXRSZDPDV4NVC735DKY2TRUWZH6T4V))
- CondiDex alias: `condidex-testnet-20270101101521`
- CondiDex WASM hash: `2ee1a7d3990cae981bb53fe592f383dce5d9239bb876ffb2170ca98a03fb0ba3`
- CondiDex trade asset: XLM SAC `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`
- CondiDex fee asset: Circle USDC SAC `CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA`
- FastOracle allowlist: XLM, Circle USDC, Circle EURC
- FastOracle deployment transaction: https://stellar.expert/explorer/testnet/tx/cfc8d9e666e59ab46fe384d37360b0512f2c185792f0872904f861859d8f1d9c
- FastOracle initialization: https://stellar.expert/explorer/testnet/tx/a1d8590a7b5810b82647394528eda6376fbd9a649e3d2403f647c0db5073386c
- CondiDex deployment transaction: https://stellar.expert/explorer/testnet/tx/958ec7e35e74ba6b322def4e0f604aa10b9bb5ef58955d360db0655f8960de97
- CondiDex initialization: https://stellar.expert/explorer/testnet/tx/55fdbcf2b427106bc22b76bb753c12193d916c17556c92c707739e400529eb04
- CondiDex funding-caller approval: https://stellar.expert/explorer/testnet/tx/782668706faa546fc693b9a22fddd69a4ca6a4fb56d049004f0258f6ccf66923

At the time of this historical deployment, the requester had a USDC trustline but no USDC balance. The current deployment and funded positive-fee flow are documented below.

### Live CondiDex-funded order smoke test (`order_id = 0`, `request_id = 0`)

The historical live test used zero fees because the requester’s Circle USDC trustline was empty. It confirms the on-chain request, funding, solver execution, adjudicator settlement, and CondiDex finalization route; it does not confirm positive USDC fee movement.

- Order amount: `100000` stroops (`0.01 XLM`); CondiDex fee: `0` USDC; FastOracle fee: `0` USDC
- Execution capital: `10000` stroops (`0.001 XLM`); solver max fee: `10000` stroops; adjudicator accepted a `5000` stroop solver fee
- Deadline: `2027-01-01 12:19:52 UTC` (two hours after request submission)
- Requester `create_order`: https://stellar.expert/explorer/testnet/tx/573918cd1bc28f938e24fd84e5e1e5488895b7f8ca4ceca5289c19b4bd44e86f
- CondiDex admin funding transaction: https://stellar.expert/explorer/testnet/tx/6f58e09f971c614b8c5015d302f4482de6af102c036a832fd5afdd62c6857720
- Solver `fill`: https://stellar.expert/explorer/testnet/tx/b67bb99954caed92c454ff6f82ba8b125e006d8f6650a02102cd8c20a8489360
- Adjudicator `settle`: https://stellar.expert/explorer/testnet/tx/b73839b46bb22c16773ec9249b917ce1e824ce85c2a84a33d3a58276cccbe926
- CondiDex `finalize_order`: https://stellar.expert/explorer/testnet/tx/8c6a12a3183f9fae8ad341c1083c26a8a55d1c4461a689e65d333d96e022c3ad
- Readback: order `finalized = true`; FastOracle request `status = Settled`, `accepted = true`, `amount_spent = 10000`, `settled_solver_fee = 5000`.
- FastOracle paid the solver `15000` stroops and returned `85000` stroops to CondiDex; CondiDex returned the `85000` stroop unused principal to the requester. FastOracle and CondiDex XLM balances for this order are both `0` after finalization.
- The condition and evidence were demo bytes (`price >= 100` and `live-demo-evidence`); no real-world condition was verified.

This earlier smoke test used zero USDC fees. The latest deployment below exercises positive USDC fees in the one-call order flow.


## Latest single-call CondiDex → FastOracle deployment (2027-01-01)

This version makes request registration part of the requester’s `create_order` transaction. The call takes requester, condition, deadline, payload, order amount, CondiDex fee, FastOracle fee, execution capital, maximum solver fee, and adjudicator. There is no per-order admin call. This deployment still used a one-time caller allowlist; the latest deployment below removes that requirement.

- Stellar CLI: `30.1.0`
- FastOracle: `CCNEVALP6ISS3JHYPQSZK3L65DNLJB7INDXLGZZCTYFFEKAXWMIVHELT` ([explorer](https://lab.stellar.org/r/testnet/contract/CCNEVALP6ISS3JHYPQSZK3L65DNLJB7INDXLGZZCTYFFEKAXWMIVHELT))
- FastOracle alias: `fastoracle-testnet-20270101104433`
- FastOracle WASM hash: `980f95d58d6c15d6c73c86297cec98400483b9a77a264287ebdde7b4fd38521a`
- CondiDex: `CBP4BAKRX3UVAOKN5KZZMUWPYNXS4UOIIJP6W7RQDOEYGS5D3QFH7H6U` ([explorer](https://lab.stellar.org/r/testnet/contract/CBP4BAKRX3UVAOKN5KZZMUWPYNXS4UOIIJP6W7RQDOEYGS5D3QFH7H6U))
- CondiDex alias: `condidex-testnet-20270101104433`
- CondiDex WASM hash: `a6d8c2a57a0b364cba41a30252a692d4e3c1ef11017cfa0e2c0330791ddd4a71`
- FastOracle deployment: https://stellar.expert/explorer/testnet/tx/f251568c69cf9f1b633b909a1f96d1ab4c7213eddd8f72450a4117e63a028886
- FastOracle initialization: https://stellar.expert/explorer/testnet/tx/892b17ce3dd4125602aca2b950b6ce43e0fb5ea33b1e02c3839ac4ff11b9aced
- CondiDex deployment: https://stellar.expert/explorer/testnet/tx/fdcd8781e005a6a193728606aca7d7194c3918af48a8f8b04ff4d56f2d2a90f7
- CondiDex initialization: https://stellar.expert/explorer/testnet/tx/2aaa79d398bc7fd8a30389ccc37b9680cf1ec69dd0f5a994560a9e05922a5cee
- FastOracle allowed XLM, USDC, and EURC and approved this CondiDex contract as a funding caller (historical setup, removed in the latest deployment).
- The `fastoracle-admin` account is the CondiDex admin and FastOracle fee recipient. It has a USDC trustline so accepted fees can be paid.

### Live single-call order test (`order_id = 0`, `request_id = 0`)

The requester made one `create_order` call with a 100,000-stroop XLM order, a 100,000-stroop CondiDex USDC fee (0.01 USDC), and a 50,000-stroop FastOracle USDC fee (0.005 USDC). That transaction transferred all assets and emitted FastOracle’s `ConditionalExecutionRequested` event. The FastOracle request read back as `Open`, meaning available for solver fill.

- Requester `create_order` and FastOracle discovery event: https://stellar.expert/explorer/testnet/tx/63e7dd2b16cfe39f78dfec424baa8dc2741d01186a47eb290cb4628620ed9cc9
- Solver fill: https://stellar.expert/explorer/testnet/tx/870ffafad9edcd34434afa7c30ca99935382dc5297319191f91d088884a395c4
- Adjudicator settlement: https://stellar.expert/explorer/testnet/tx/51a360673dd658073a0eb77273734503083a8d699f4751720b495f8e4961acb6
- CondiDex finalization: https://stellar.expert/explorer/testnet/tx/89a3ecabf240141373c2c59c75ba7b0fc5b043617dc87b30e6608f2855ea72a5
- The solver executed 10,000 stroops; the adjudicator accepted and set a 5,000-stroop solver fee. FastOracle paid the solver 15,000 stroops total, paid 50,000 USDC stroops (0.005 USDC) to the FastOracle admin, and returned 85,000 XLM stroops to CondiDex. CondiDex returned that 85,000-stroop unused principal to the requester.
- Final accounting readback: CondiDex retained 100,000 USDC stroops (0.01 USDC); FastOracle retained 0 USDC and 0 XLM; CondiDex retained 0 XLM. The requester paid 150,000 USDC stroops (0.015 USDC) in total fees.
- FastOracle request readback: `status = Settled`, `accepted = true`, `amount_spent = 10000`, `settled_solver_fee = 5000`; CondiDex order readback: `finalized = true`.
- Condition and evidence were demo bytes, not verified real-world data. `review_period = 0` was used for this Testnet smoke test.


## Latest deployment without caller allowlisting (2027-01-01)

At the time of this Testnet deployment, the FastOracle entrypoint was named `request_prefunded` and CondiDex funded trade backing and a separate USDC amount atomically. This pair is superseded by the full-value fee-pool deployment at the end of this document.

- FastOracle: `CAJSW73QUTGZG7PF2BBCU4WCXBLHRLGHYNAMV5RWNNTSUG3OEYQTGPPI` ([explorer](https://lab.stellar.org/r/testnet/contract/CAJSW73QUTGZG7PF2BBCU4WCXBLHRLGHYNAMV5RWNNTSUG3OEYQTGPPI))
- FastOracle alias: `fastoracle-testnet-20270101105704`
- FastOracle WASM hash: `c56e3343a70bab366aeeab9cfc8012b9f240b5d4961545441079206b9ee994b2`
- CondiDex: `CBMGA6RJA3BF64BT4IOUBEAVS2GKKIVRBHQ6TZZ4GD23O75VDLZKZKCG` ([explorer](https://lab.stellar.org/r/testnet/contract/CBMGA6RJA3BF64BT4IOUBEAVS2GKKIVRBHQ6TZZ4GD23O75VDLZKZKCG))
- CondiDex alias: `condidex-testnet-20270101105704`
- CondiDex WASM hash: `a6d8c2a57a0b364cba41a30252a692d4e3c1ef11017cfa0e2c0330791ddd4a71`
- FastOracle deployment: https://stellar.expert/explorer/testnet/tx/53eed5c128835fbe62765fa843a9721a946b84531dd466e680a9713b3d326a44
- FastOracle initialization: https://stellar.expert/explorer/testnet/tx/ff2f8eda6f36b88218950ac66387d36e4498aa54c43feb51112db583d76d7cca
- CondiDex deployment: https://stellar.expert/explorer/testnet/tx/a3589499f725c6142d171b6882026ccce7b6f325a706afb1b72d8a952c0c45c6
- CondiDex initialization: https://stellar.expert/explorer/testnet/tx/c2ea8522b6906aeb9dce5c94c023d13f85d789f9b753fd1e3cb302ed890efcf3
- FastOracle allowlist: XLM, Circle USDC, and Circle EURC. There is no caller allowlist.

### Full-value reimbursement and fee-pool implementation

CondiDex `execution_capital` equals the full `order_amount`. The solver transfers that entire amount to the target recipient. FastOracle reimburses the full trade amount from the trade-token escrow and pays the adjudicator-approved solver fee from the separate FastOracle USDC fee balance. Any fee balance left after that payment goes to FastOracle's configured fee recipient. Rejection or expiry returns the trade backing and the entire FastOracle fee balance to CondiDex for refund to the requester. CondiDex's own USDC fee remains separate.

The order request, trade backing, and fee balance are still created atomically by one CondiDex `create_order` transaction. The FastOracle request event is emitted in that transaction. The local integration test covers the accepted route with a `1,000,000`-stroop trade amount, a `5,000`-USDC-stroop FastOracle fee pool, and a `4,000`-USDC-stroop solver payout, plus rejected and expired fee refunds.

- FastOracle WASM hash: `7ba8cf8e61d668ad0119f6656e2f30c8901567b5d9fa98bee3e846a285a50004`
- CondiDex WASM hash: `26ed6911ba99e2e45f34edcac97577da8ec13a2f8b149d0283d148f974bc6530`
- Verification: `cargo test --manifest-path Contracts/Cargo.toml` (3 passed) and Stellar CLI 30.1.0 production contract build succeeded.

### Live one-call request and settlement (`order_id = 0`, `request_id = 0`)

The requester called CondiDex `create_order` once with `100000` stroops XLM, `100000` USDC stroops for CondiDex (`0.01 USDC`), `50000` USDC stroops for FastOracle (`0.005 USDC`), `10000` stroops execution capital, a `10000` stroop maximum solver fee, and the adjudicator address. The same transaction transferred the funds and emitted FastOracle `ConditionalExecutionRequested`. FastOracle readback showed `status = Open` before solver execution.

- Single requester transaction and FastOracle request event: https://stellar.expert/explorer/testnet/tx/74d252b4e82e7b5a83704036d790da23c94720dacb891fe558eff6e9d5d2841f
- Solver fill: https://stellar.expert/explorer/testnet/tx/114fa041134c56effece5167b060b5c61a9aaffed877d72d9f8974c97956c306
- Adjudicator settlement: https://stellar.expert/explorer/testnet/tx/7596213ac91c0abebc86f9381475fff3266a497baa0ff954600e0ca0e955a69a
- CondiDex finalization: https://stellar.expert/explorer/testnet/tx/7aa26985cac7ae18ce1008b2b0509157d8d06720547ff2da0dd35183b17fe301
- Accepted accounting: FastOracle reimbursed `10000` stroops to the solver and paid a `5000` stroop solver fee; it paid `50000` USDC stroops to the FastOracle admin. It returned `85000` XLM stroops to CondiDex, which returned those to the requester.
- Final balances for this order: requester paid `150000` USDC stroops (`0.015 USDC`) in combined fees; CondiDex retained `100000` USDC stroops (`0.01 USDC`); FastOracle admin received `50000` USDC stroops (`0.005 USDC`); FastOracle and CondiDex held `0` order XLM and FastOracle held `0` USDC.
- Final readback: CondiDex order `finalized = true`; FastOracle request `status = Settled`, `accepted = true`, `settled_solver_fee = 5000`.
- The price condition and evidence were demo bytes, not real-world verification. The adjudicator used `review_period = 0` for this Testnet smoke test.

## Current terminology deployment (`request_prefunded`, 2027-01-01)

The FastOracle entrypoint is named `request_prefunded`; its authorized funding account is called `funder`. This wording describes the account that supplies the backing and fee before the request is registered. CondiDex calls this entrypoint inside `create_order`, so the requester still makes one transaction and the FastOracle discovery event is emitted in that same transaction.

- Stellar CLI: `30.1.0`
- FastOracle: `CCRNQXOPTSOLWVPSO6KLYJPYNGQPU7CBGZLTX3A5FJTI5SZX4JS3CJVU` ([explorer](https://lab.stellar.org/r/testnet/contract/CCRNQXOPTSOLWVPSO6KLYJPYNGQPU7CBGZLTX3A5FJTI5SZX4JS3CJVU))
- FastOracle alias: `fastoracle-testnet-20270101110448`
- FastOracle WASM hash: `bbaeb0a53f077281cf019df89c4801f57cbca380665c5841abf3161db0598658`
- CondiDex: `CBNNXDF4OK4EZMPVVLUJ2GYAKV7KDQCOWWCKR2LLPC4BALL5KRYRYVNO` ([explorer](https://lab.stellar.org/r/testnet/contract/CBNNXDF4OK4EZMPVVLUJ2GYAKV7KDQCOWWCKR2LLPC4BALL5KRYRYVNO))
- CondiDex alias: `condidex-testnet-20270101110448`
- CondiDex WASM hash: `e51bad8c957d060941d377f750d183b861fa42604ac0498c53445da84d2d873b`
- FastOracle WASM upload: https://stellar.expert/explorer/testnet/tx/b7712596b8a89504b05625984c71f35e0dd55a132b2e96a100011cc8f7bd9727
- FastOracle deployment: https://stellar.expert/explorer/testnet/tx/bc360843ccc3610f22128bcc99504152102eb48c5d91389ee0474593f4f98dcc
- FastOracle initialization: https://stellar.expert/explorer/testnet/tx/07cb4c207a6e7790799262fea98587644614f0643adaa049f47a3c3f05abb5d7
- CondiDex WASM upload: https://stellar.expert/explorer/testnet/tx/abc0db4cba6cd1365cf9d0509d115abdf2bc2465bb187a46c38153036d3524c2
- CondiDex deployment: https://stellar.expert/explorer/testnet/tx/5ba1eebadcaa258579f4ad143ed2c9e926182ffc95e9bb6490a82bb7e203b89f
- CondiDex initialization with the new FastOracle address: https://stellar.expert/explorer/testnet/tx/83ac836f8d4c5d1ce8d05b6d5abe7678892b64ee1b09333f0f87caa9b5a6a16d
- FastOracle allowlist transactions: EURC `239e1232f5389b3c11f25b884d73dd317737284d8cf8baaf737d8a08aa2fd9b6`; XLM `fd171a34d9db356756e0aea097620a48650090c57a54bea59b65d454469980e2`; USDC `9746121403d3118bfe3352d0ad4228cf514085b9912d303dd0713c617c9364dc`
- Deployment source account: `deployer`; FastOracle and CondiDex admin: `fastoracle-admin`
- The deploy script confirmed FastOracle initialization and all three allowed assets through Testnet reads before it deployed CondiDex.
- Local compatibility check: `cargo test --manifest-path Contracts/Cargo.toml` passed (3 tests), including the one-call CondiDex-to-FastOracle order registration and settlement test.

## Latest live full-value fee-pool deployment and test (2027-01-01)

The deployed flow collects trade value and both USDC fee amounts in one requester `create_order` transaction. The trade amount is the full value the solver fronts. FastOracle separately tracks the USDC fee pool and routes the adjudicator-approved solver fee from that pool.

- Stellar CLI: `30.1.0`
- FastOracle: `CBVAX6JWQXT3KZ5VEPPSQZQCVE3RYZIEVUHCUSUTSSCNUGU5HK22EAQE` ([explorer](https://lab.stellar.org/r/testnet/contract/CBVAX6JWQXT3KZ5VEPPSQZQCVE3RYZIEVUHCUSUTSSCNUGU5HK22EAQE))
- FastOracle alias: `fastoracle-testnet-20270101114850`
- FastOracle WASM hash: `7ba8cf8e61d668ad0119f6656e2f30c8901567b5d9fa98bee3e846a285a50004`
- CondiDex: `CCYLAAOHXLDJYOZNGTQLTZSLCCY6HBYKTGIYODMR2EGJ4XKSQDMZLPC7` ([explorer](https://lab.stellar.org/r/testnet/contract/CCYLAAOHXLDJYOZNGTQLTZSLCCY6HBYKTGIYODMR2EGJ4XKSQDMZLPC7))
- CondiDex alias: `condidex-testnet-20270101120223`
- CondiDex WASM hash: `26ed6911ba99e2e45f34edcac97577da8ec13a2f8b149d0283d148f974bc6530`
- FastOracle deployment: https://stellar.expert/explorer/testnet/tx/472637063eae4a6c5a4af0f4eab6e602056ed9745a9f1f9dd0670e2148bc8cb0
- FastOracle initialization: https://stellar.expert/explorer/testnet/tx/8ee777093e07d31a0047749078ce6f7a8253421a1a2a3bff0cf61a1a5d86774d
- FastOracle allowed XLM: https://stellar.expert/explorer/testnet/tx/5961af20b36e78013786e844b1061e8ea8ef648e1a804550c606b786febb08e1
- FastOracle allowed USDC: https://stellar.expert/explorer/testnet/tx/96b1598530949ac77635c9c26ff9ec80b67daa9ad8096a0be0b344ca5cf91cb4
- FastOracle allowed EURC: https://stellar.expert/explorer/testnet/tx/b7e34b3481ab708d230167990289ddd394749c4ec21ea10be459530064a1440a
- CondiDex deployment: https://stellar.expert/explorer/testnet/tx/2aca4c6f7f622dc7dbf8dc0e1dce467dc151a4962cedb656cc6cd08c61375edd
- CondiDex initialization linked to FastOracle: https://stellar.expert/explorer/testnet/tx/11fb6af2117eb59476b2afeba6ac633cbd935024e2d82c4589556675e3650510
- Solver USDC trustline, required for USDC solver-fee payouts: https://stellar.expert/explorer/testnet/tx/2e78e89eab0b80dd2c38d8b702b642a6cedd32fd19904e45f9afb7a60557ece8
- Admin: `fastoracle-admin`; deployer: `deployer`

Each order used `100` XLM stroops (`0.00001 XLM`), a `2` USDC-stroop CondiDex fee (`0.0000002 USDC`), a `10` USDC-stroop FastOracle fee pool (`0.000001 USDC`), and a maximum solver fee of `5` USDC stroops. The requester transaction sent the trade value and both USDC fees together; FastOracle emitted `ConditionalExecutionRequested` in that same transaction.

### Accepted order (`order_id = 0`, `request_id = 2`)

- Requester create and discovery event: https://stellar.expert/explorer/testnet/tx/98a8ce2951d36a775d19ebc724e775c4ce46c6105a8e5d3431d4c0ac8eb2a1b1
- Solver fill: https://stellar.expert/explorer/testnet/tx/0b4ae5612ee4d17044b0c7fa03b09c0aac212ed78f97702d8339346bd2228d61
- Adjudicator accepted with a `4` USDC-stroop solver fee: https://stellar.expert/explorer/testnet/tx/17f4a085ba1b67239f9dc1cd5bd287c3cb5c7d4feea5129922519b22d6293eec
- CondiDex finalization: https://stellar.expert/explorer/testnet/tx/8c647fbbd938d64c38421d65fe49ded9df67715f78f64c204e0c1fe8419673bc
- Observed transfers: solver sent `100` XLM stroops to the recipient and got `100` back from FastOracle trade escrow; solver received `4` USDC stroops; FastOracle's configured fee recipient received the remaining `6` USDC stroops. CondiDex retained `2` USDC stroops. FastOracle ended with zero XLM and USDC balances.
- Readback: request `Settled`, accepted, `amount_spent = 100`, `settled_solver_fee = 4`; order `finalized = true`. Finalization event reports `trade_refund = 0` and `fastoracle_fee_refund_usdc = 0` separately.

### Rejected order (`order_id = 1`, `request_id = 3`)

- Requester create and discovery event: https://stellar.expert/explorer/testnet/tx/519cade68d170de817090450ef8f40d227f0063e1c957a6e90fdc6e9374b28fc
- Solver fill: https://stellar.expert/explorer/testnet/tx/173b9c7904a52ba3f5eb56597a7acd8318b6eb16fb9087e79de6ab664ba8ed9c
- Adjudicator rejected: https://stellar.expert/explorer/testnet/tx/aac9e158843b5e6e05161d1e460025ade8803c9e217e86f7b07d0966561aacc8
- CondiDex finalization: https://stellar.expert/explorer/testnet/tx/7180fcc4627bda8c1be086b469bfe3be06e220e3a1e01d260259c0c8e9faf5ab
- Observed refunds: CondiDex returned `100` XLM stroops and `10` USDC stroops to the requester. CondiDex retained its separate `2` USDC-stroop fee. The solver received no reimbursement or solver fee for the rejected fill.
- Readback: request `Settled`, rejected, `amount_spent = 100`, `settled_solver_fee = 0`; order `finalized = false`. Finalization event reports `trade_refund = 100` and `fastoracle_fee_refund_usdc = 10` separately, without adding values from different assets.

Conditions and evidence in both orders were demo bytes; the adjudicator decision was manually supplied. This validates live accounting and call flow, not real-world evidence verification.
