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

## Two-hour XLM request

- Request ID: `1`
- Request transaction: https://stellar.expert/explorer/testnet/tx/e2d0b1e4d1e4e7ccaab2716e8515078b7c0af8f7938cd5d3d8ac1d5f3001eccc
- Requester: `requester` (`GAWLT7FHDB5PPJ3RJ27GU5SN2O2A6YTL3BK6FJUPXJ6ACOYDQJLEBCDP`)
- Escrow: `100000` stroops = `0.01 XLM`
- Execution capital: `10000` stroops = `0.001 XLM`
- Maximum solver fee: `10000` stroops = `0.001 XLM`
- Deadline: `2027-01-01 08:25:53 UTC` (two hours after the latest Testnet ledger time at submission)
- Status and escrow balance were read back on-chain: `Open`, `100000` stroops held by FastOracle
- Target: FastOracle contract placeholder; no `execute` method is deployed, so this request is discoverable but cannot be filled yet

## Still needed for a full request flow

Deploy a target contract implementing `execute(solver, execution_capital, payload)`; define the off-chain condition/evidence process; and decide the review-period rule. Currently, `settle` receives the review period as a call argument, so the adjudicator can choose it when settling. Requesters also need the escrow token balance—and a trustline for USDC or EURC.

Each request must name its adjudicator address. The `adjudicator` CLI identity can be used; it must submit the authenticated `settle` call after the review period. All participating accounts need XLM for transaction fees. The deployed contract is initialized and configured for escrow tokens, but no target contract or live request flow has been deployed or exercised yet.
