import { Buffer } from "buffer";
import { Address } from "@stellar/stellar-sdk";
import {
  AssembledTransaction,
  Client as ContractClient,
  ClientOptions as ContractClientOptions,
  MethodOptions,
  Result,
  Spec as ContractSpec,
} from "@stellar/stellar-sdk/contract";
import type {
  u32,
  i32,
  u64,
  i64,
  u128,
  i128,
  u256,
  i256,
  Option,
  Timepoint,
  Duration,
} from "@stellar/stellar-sdk/contract";
export * from "@stellar/stellar-sdk";
export * as contract from "@stellar/stellar-sdk/contract";
export * as rpc from "@stellar/stellar-sdk/rpc";

if (typeof window !== "undefined") {
  //@ts-ignore Buffer exists
  window.Buffer = window.Buffer || Buffer;
}


export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBVAX6JWQXT3KZ5VEPPSQZQCVE3RYZIEVUHCUSUTSSCNUGU5HK22EAQE",
  }
} as const

export const Errors = {
  1: {message:"InvalidAmount"},
  2: {message:"RequestNotFound"},
  3: {message:"RequestExpired"},
  4: {message:"AlreadyFilled"},
  5: {message:"WrongSolver"},
  6: {message:"NotReadyToSettle"},
  7: {message:"InvalidOutcome"},
  8: {message:"EscrowTooSmall"},
  9: {message:"WrongRequester"},
  10: {message:"AlreadyInitialized"},
  11: {message:"NotAdmin"},
  12: {message:"UnsupportedAsset"},
  13: {message:"InsufficientBacking"}
}

export type Status = {tag: "Open", values: void} | {tag: "Pending", values: void} | {tag: "Settled", values: void};


export interface Request {
  accepted: Option<boolean>;
  adjudicator: string;
  amount_spent: Option<i128>;
  condition: Buffer;
  deadline: u64;
  escrow_amount: i128;
  escrow_asset: string;
  evidence_hash: Option<Buffer>;
  execution_capital: i128;
  filled_at: u64;
  max_solver_fee: i128;
  oracle_fee: i128;
  oracle_fee_asset: string;
  payload: Buffer;
  requester: string;
  result_recipient: Option<string>;
  settled_solver_fee: Option<i128>;
  solver: Option<string>;
  status: Status;
  target: string;
}






/**
 * Values FastOracle reports to CondiDex after settlement. `solver_fee` uses
 * `oracle_fee_asset`; `execution_capital` uses the trade escrow asset.
 */
export interface FastOracleSettlement {
  accepted: boolean;
  escrow_amount: i128;
  execution_capital: i128;
  oracle_fee: i128;
  oracle_fee_asset: string;
  solver_fee: i128;
}

export interface Client {
  /**
   * Construct and simulate a fill transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  fill: ({request_id, solver, execution_capital, evidence_hash}: {request_id: u64, solver: string, execution_capital: i128, evidence_hash: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a settle transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  settle: ({request_id, adjudicator, accepted, solver_fee, review_period}: {request_id: u64, adjudicator: string, accepted: boolean, solver_fee: i128, review_period: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a request transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  request: ({requester, target, condition, deadline, escrow_asset, escrow_amount, execution_capital, max_solver_fee, oracle_fee_asset, oracle_fee, adjudicator, payload}: {requester: string, target: string, condition: Buffer, deadline: u64, escrow_asset: string, escrow_amount: i128, execution_capital: i128, max_solver_fee: i128, oracle_fee_asset: string, oracle_fee: i128, adjudicator: string, payload: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_request transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_request: ({request_id}: {request_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Request>>>

  /**
   * Construct and simulate a refund_expired transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  refund_expired: ({request_id, requester}: {request_id: u64, requester: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a is_asset_allowed transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  is_asset_allowed: ({asset}: {asset: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a request_prefunded transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Create a FastOracle request backed by funds the authenticated funder already deposited.
   * `escrow_amount` is the full solver-funded trade value; `max_solver_fee` is denominated
   * in `oracle_fee_asset` and reserved from `oracle_fee`, not deducted from trade backing.
   */
  request_prefunded: ({funder, target, condition, deadline, escrow_asset, escrow_amount, execution_capital, max_solver_fee, oracle_fee_asset, oracle_fee, adjudicator, payload}: {funder: string, target: string, condition: Buffer, deadline: u64, escrow_asset: string, escrow_amount: i128, execution_capital: i128, max_solver_fee: i128, oracle_fee_asset: string, oracle_fee: i128, adjudicator: string, payload: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a set_asset_allowed transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  set_asset_allowed: ({admin, asset, approved}: {admin: string, asset: string, approved: boolean}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a settlement_details transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  settlement_details: ({request_id}: {request_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<FastOracleSettlement>>>

  /**
   * Construct and simulate a settlement_outcome transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  settlement_outcome: ({request_id}: {request_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<boolean>>>

}
export class Client extends ContractClient {
  static async deploy<T = Client>(
    /** Options for initializing a Client as well as for calling a method, with extras specific to deploying. */
    options: MethodOptions &
      Omit<ContractClientOptions, "contractId"> & {
        /** The hash of the Wasm blob, which must already be installed on-chain. */
        wasmHash: Buffer | string;
        /** Salt used to generate the contract's ID. Passed through to {@link Operation.createCustomContract}. Default: random. */
        salt?: Buffer | Uint8Array;
        /** The format used to decode `wasmHash`, if it's provided as a string. */
        format?: "hex" | "base64";
      }
  ): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(null, options)
  }
  constructor(public readonly options: ContractClientOptions) {
    super(
      new ContractSpec([ "AAAAAAAAAAAAAAAEZmlsbAAAAAQAAAAAAAAACnJlcXVlc3RfaWQAAAAAAAYAAAAAAAAABnNvbHZlcgAAAAAAEwAAAAAAAAARZXhlY3V0aW9uX2NhcGl0YWwAAAAAAAALAAAAAAAAAA1ldmlkZW5jZV9oYXNoAAAAAAAADgAAAAEAAAPpAAAAAgAAB9AAAAAFRXJyb3IAAAA=",
        "AAAAAAAAAAAAAAAGc2V0dGxlAAAAAAAFAAAAAAAAAApyZXF1ZXN0X2lkAAAAAAAGAAAAAAAAAAthZGp1ZGljYXRvcgAAAAATAAAAAAAAAAhhY2NlcHRlZAAAAAEAAAAAAAAACnNvbHZlcl9mZWUAAAAAAAsAAAAAAAAADXJldmlld19wZXJpb2QAAAAAAAAGAAAAAQAAA+kAAAACAAAH0AAAAAVFcnJvcgAAAA==",
        "AAAAAAAAAAAAAAAHcmVxdWVzdAAAAAAMAAAAAAAAAAlyZXF1ZXN0ZXIAAAAAAAATAAAAAAAAAAZ0YXJnZXQAAAAAABMAAAAAAAAACWNvbmRpdGlvbgAAAAAAAA4AAAAAAAAACGRlYWRsaW5lAAAABgAAAAAAAAAMZXNjcm93X2Fzc2V0AAAAEwAAAAAAAAANZXNjcm93X2Ftb3VudAAAAAAAAAsAAAAAAAAAEWV4ZWN1dGlvbl9jYXBpdGFsAAAAAAAACwAAAAAAAAAObWF4X3NvbHZlcl9mZWUAAAAAAAsAAAAAAAAAEG9yYWNsZV9mZWVfYXNzZXQAAAATAAAAAAAAAApvcmFjbGVfZmVlAAAAAAALAAAAAAAAAAthZGp1ZGljYXRvcgAAAAATAAAAAAAAAAdwYXlsb2FkAAAAAA4AAAABAAAD6QAAAAYAAAfQAAAABUVycm9yAAAA",
        "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAACAAAH0AAAAAVFcnJvcgAAAA==",
        "AAAAAAAAAAAAAAALZ2V0X3JlcXVlc3QAAAAAAQAAAAAAAAAKcmVxdWVzdF9pZAAAAAAABgAAAAEAAAPpAAAH0AAAAAdSZXF1ZXN0AAAAB9AAAAAFRXJyb3IAAAA=",
        "AAAAAAAAAAAAAAAOcmVmdW5kX2V4cGlyZWQAAAAAAAIAAAAAAAAACnJlcXVlc3RfaWQAAAAAAAYAAAAAAAAACXJlcXVlc3RlcgAAAAAAABMAAAABAAAD6QAAAAIAAAfQAAAABUVycm9yAAAA",
        "AAAAAAAAAAAAAAAQaXNfYXNzZXRfYWxsb3dlZAAAAAEAAAAAAAAABWFzc2V0AAAAAAAAEwAAAAEAAAAB",
        "AAAAAAAAAQVDcmVhdGUgYSBGYXN0T3JhY2xlIHJlcXVlc3QgYmFja2VkIGJ5IGZ1bmRzIHRoZSBhdXRoZW50aWNhdGVkIGZ1bmRlciBhbHJlYWR5IGRlcG9zaXRlZC4KYGVzY3Jvd19hbW91bnRgIGlzIHRoZSBmdWxsIHNvbHZlci1mdW5kZWQgdHJhZGUgdmFsdWU7IGBtYXhfc29sdmVyX2ZlZWAgaXMgZGVub21pbmF0ZWQKaW4gYG9yYWNsZV9mZWVfYXNzZXRgIGFuZCByZXNlcnZlZCBmcm9tIGBvcmFjbGVfZmVlYCwgbm90IGRlZHVjdGVkIGZyb20gdHJhZGUgYmFja2luZy4AAAAAAAARcmVxdWVzdF9wcmVmdW5kZWQAAAAAAAAMAAAAAAAAAAZmdW5kZXIAAAAAABMAAAAAAAAABnRhcmdldAAAAAAAEwAAAAAAAAAJY29uZGl0aW9uAAAAAAAADgAAAAAAAAAIZGVhZGxpbmUAAAAGAAAAAAAAAAxlc2Nyb3dfYXNzZXQAAAATAAAAAAAAAA1lc2Nyb3dfYW1vdW50AAAAAAAACwAAAAAAAAARZXhlY3V0aW9uX2NhcGl0YWwAAAAAAAALAAAAAAAAAA5tYXhfc29sdmVyX2ZlZQAAAAAACwAAAAAAAAAQb3JhY2xlX2ZlZV9hc3NldAAAABMAAAAAAAAACm9yYWNsZV9mZWUAAAAAAAsAAAAAAAAAC2FkanVkaWNhdG9yAAAAABMAAAAAAAAAB3BheWxvYWQAAAAADgAAAAEAAAPpAAAABgAAB9AAAAAFRXJyb3IAAAA=",
        "AAAAAAAAAAAAAAARc2V0X2Fzc2V0X2FsbG93ZWQAAAAAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABWFzc2V0AAAAAAAAEwAAAAAAAAAIYXBwcm92ZWQAAAABAAAAAQAAA+kAAAACAAAH0AAAAAVFcnJvcgAAAA==",
        "AAAAAAAAAAAAAAASc2V0dGxlbWVudF9kZXRhaWxzAAAAAAABAAAAAAAAAApyZXF1ZXN0X2lkAAAAAAAGAAAAAQAAA+gAAAfQAAAAFEZhc3RPcmFjbGVTZXR0bGVtZW50",
        "AAAAAAAAAAAAAAASc2V0dGxlbWVudF9vdXRjb21lAAAAAAABAAAAAAAAAApyZXF1ZXN0X2lkAAAAAAAGAAAAAQAAA+gAAAAB",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAADQAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAAAEAAAAAAAAAD1JlcXVlc3ROb3RGb3VuZAAAAAACAAAAAAAAAA5SZXF1ZXN0RXhwaXJlZAAAAAAAAwAAAAAAAAANQWxyZWFkeUZpbGxlZAAAAAAAAAQAAAAAAAAAC1dyb25nU29sdmVyAAAAAAUAAAAAAAAAEE5vdFJlYWR5VG9TZXR0bGUAAAAGAAAAAAAAAA5JbnZhbGlkT3V0Y29tZQAAAAAABwAAAAAAAAAORXNjcm93VG9vU21hbGwAAAAAAAgAAAAAAAAADldyb25nUmVxdWVzdGVyAAAAAAAJAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAoAAAAAAAAACE5vdEFkbWluAAAACwAAAAAAAAAQVW5zdXBwb3J0ZWRBc3NldAAAAAwAAAAAAAAAE0luc3VmZmljaWVudEJhY2tpbmcAAAAADQ==",
        "AAAAAgAAAAAAAAAAAAAABlN0YXR1cwAAAAAAAwAAAAAAAAAAAAAABE9wZW4AAAAAAAAAAAAAAAdQZW5kaW5nAAAAAAAAAAAAAAAAB1NldHRsZWQA",
        "AAAAAQAAAAAAAAAAAAAAB1JlcXVlc3QAAAAAFAAAAAAAAAAIYWNjZXB0ZWQAAAPoAAAAAQAAAAAAAAALYWRqdWRpY2F0b3IAAAAAEwAAAAAAAAAMYW1vdW50X3NwZW50AAAD6AAAAAsAAAAAAAAACWNvbmRpdGlvbgAAAAAAAA4AAAAAAAAACGRlYWRsaW5lAAAABgAAAAAAAAANZXNjcm93X2Ftb3VudAAAAAAAAAsAAAAAAAAADGVzY3Jvd19hc3NldAAAABMAAAAAAAAADWV2aWRlbmNlX2hhc2gAAAAAAAPoAAAADgAAAAAAAAARZXhlY3V0aW9uX2NhcGl0YWwAAAAAAAALAAAAAAAAAAlmaWxsZWRfYXQAAAAAAAAGAAAAAAAAAA5tYXhfc29sdmVyX2ZlZQAAAAAACwAAAAAAAAAKb3JhY2xlX2ZlZQAAAAAACwAAAAAAAAAQb3JhY2xlX2ZlZV9hc3NldAAAABMAAAAAAAAAB3BheWxvYWQAAAAADgAAAAAAAAAJcmVxdWVzdGVyAAAAAAAAEwAAAAAAAAAQcmVzdWx0X3JlY2lwaWVudAAAA+gAAAATAAAAAAAAABJzZXR0bGVkX3NvbHZlcl9mZWUAAAAAA+gAAAALAAAAAAAAAAZzb2x2ZXIAAAAAA+gAAAATAAAAAAAAAAZzdGF0dXMAAAAAB9AAAAAGU3RhdHVzAAAAAAAAAAAABnRhcmdldAAAAAAAEw==",
        "AAAABQAAAAAAAAAAAAAADlJlcXVlc3RTZXR0bGVkAAAAAAABAAAAD3JlcXVlc3Rfc2V0dGxlZAAAAAACAAAAAAAAAApyZXF1ZXN0X2lkAAAAAAAGAAAAAQAAAAAAAAAIYWNjZXB0ZWQAAAABAAAAAAAAAAI=",
        "AAAABQAAAAAAAAAAAAAAD0V4ZWN1dGlvbkZpbGxlZAAAAAABAAAAEGV4ZWN1dGlvbl9maWxsZWQAAAAFAAAAAAAAAApyZXF1ZXN0X2lkAAAAAAAGAAAAAQAAAAAAAAAGc29sdmVyAAAAAAATAAAAAQAAAAAAAAAJcmVjaXBpZW50AAAAAAAAEwAAAAAAAAAAAAAADGFtb3VudF9zcGVudAAAAAsAAAAAAAAAAAAAAA1ldmlkZW5jZV9oYXNoAAAAAAAADgAAAAAAAAAC",
        "AAAABQAAAAAAAAAAAAAAFEFzc2V0QXBwcm92YWxVcGRhdGVkAAAAAQAAABZhc3NldF9hcHByb3ZhbF91cGRhdGVkAAAAAAACAAAAAAAAAAVhc3NldAAAAAAAABMAAAABAAAAAAAAAAhhcHByb3ZlZAAAAAEAAAAAAAAAAg==",
        "AAAABQAAAAAAAAAAAAAAHUNvbmRpdGlvbmFsRXhlY3V0aW9uUmVxdWVzdGVkAAAAAAAAAQAAAB9jb25kaXRpb25hbF9leGVjdXRpb25fcmVxdWVzdGVkAAAAAA0AAAAAAAAACnJlcXVlc3RfaWQAAAAAAAYAAAABAAAAAAAAAAlyZXF1ZXN0ZXIAAAAAAAATAAAAAQAAAAAAAAAGdGFyZ2V0AAAAAAATAAAAAAAAAAAAAAAJY29uZGl0aW9uAAAAAAAADgAAAAAAAAAAAAAACGRlYWRsaW5lAAAABgAAAAAAAAAAAAAADGVzY3Jvd19hc3NldAAAABMAAAAAAAAAAAAAAA1lc2Nyb3dfYW1vdW50AAAAAAAACwAAAAAAAAAAAAAAEWV4ZWN1dGlvbl9jYXBpdGFsAAAAAAAACwAAAAAAAAAAAAAADm1heF9zb2x2ZXJfZmVlAAAAAAALAAAAAAAAAAAAAAAKb3JhY2xlX2ZlZQAAAAAACwAAAAAAAAAAAAAAEG9yYWNsZV9mZWVfYXNzZXQAAAATAAAAAAAAAAAAAAALYWRqdWRpY2F0b3IAAAAAEwAAAAAAAAAAAAAAB3BheWxvYWQAAAAADgAAAAAAAAAC",
        "AAAAAQAAAI5WYWx1ZXMgRmFzdE9yYWNsZSByZXBvcnRzIHRvIENvbmRpRGV4IGFmdGVyIHNldHRsZW1lbnQuIGBzb2x2ZXJfZmVlYCB1c2VzCmBvcmFjbGVfZmVlX2Fzc2V0YDsgYGV4ZWN1dGlvbl9jYXBpdGFsYCB1c2VzIHRoZSB0cmFkZSBlc2Nyb3cgYXNzZXQuAAAAAAAAAAAAFEZhc3RPcmFjbGVTZXR0bGVtZW50AAAABgAAAAAAAAAIYWNjZXB0ZWQAAAABAAAAAAAAAA1lc2Nyb3dfYW1vdW50AAAAAAAACwAAAAAAAAARZXhlY3V0aW9uX2NhcGl0YWwAAAAAAAALAAAAAAAAAApvcmFjbGVfZmVlAAAAAAALAAAAAAAAABBvcmFjbGVfZmVlX2Fzc2V0AAAAEwAAAAAAAAAKc29sdmVyX2ZlZQAAAAAACw==" ]),
      options
    )
  }
  public readonly fromJSON = {
    fill: this.txFromJSON<Result<void>>,
        settle: this.txFromJSON<Result<void>>,
        request: this.txFromJSON<Result<u64>>,
        initialize: this.txFromJSON<Result<void>>,
        get_request: this.txFromJSON<Result<Request>>,
        refund_expired: this.txFromJSON<Result<void>>,
        is_asset_allowed: this.txFromJSON<boolean>,
        request_prefunded: this.txFromJSON<Result<u64>>,
        set_asset_allowed: this.txFromJSON<Result<void>>,
        settlement_details: this.txFromJSON<Option<FastOracleSettlement>>,
        settlement_outcome: this.txFromJSON<Option<boolean>>
  }
}