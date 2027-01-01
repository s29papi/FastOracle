import { Buffer } from "node:buffer";
import { Keypair, contract, rpc, scValToNative } from "@stellar/stellar-sdk";
import { Client, type Request } from "@fastoracle/contract-bindings";
import { evaluateCondition } from "./condition.js";
import { solverNetworks } from "./network-config.js";

const REQUEST_EVENT = "conditional_execution_requested";
const DEFAULT_POLL_MS = 4_000;
const DEFAULT_LOOKBACK_LEDGERS = 10_000;
const PAGE_SIZE = 100;

interface TokenReadClient {
  balance: (args: { id: string }) => Promise<{ result: bigint }>;
}

interface WatchedRequest {
  nextCheckAt: number;
  failures: number;
  lastWaitingNoticeAt: number;
}

export interface SolverWorkerStatus {
  listening: boolean;
  conditionMode: string;
  fillEnabled: boolean;
  signerConfigured: boolean;
  allowedTargetCount: number;
  watchedRequests: number;
  latestLedger: number | null;
  lastPollAt: string | null;
  fillsSubmitted: number;
  errors: number;
}

export interface SolverWorker {
  status(): SolverWorkerStatus;
  stop(): void;
}

export function startSolverWorker(): SolverWorker {
  const enabled = process.env.SOLVER_LISTENER_ENABLED !== "false";
  const conditionMode = process.env.SOLVER_CONDITION_MODE ?? "disabled";
  const fillEnabled = process.env.SOLVER_ENABLE_FILL === "true";
  const allowedTargets = new Set(
    (process.env.SOLVER_ALLOWED_TARGETS ?? solverNetworks.testnet.allowedTargetIds.join(","))
      .split(",")
      .map((target) => target.trim())
      .filter(Boolean),
  );
  const rpcUrl = process.env.STELLAR_RPC_URL ?? solverNetworks.testnet.rpcUrl;
  const lookbackLedgers = positiveInteger(
    process.env.SOLVER_EVENT_LOOKBACK_LEDGERS,
    DEFAULT_LOOKBACK_LEDGERS,
  );
  const pollMs = positiveInteger(process.env.SOLVER_POLL_MS, DEFAULT_POLL_MS);
  const secret = process.env.SOLVER_SECRET_KEY;

  if (enabled && fillEnabled && conditionMode === "demo-v1" && !secret) {
    throw new Error("SOLVER_SECRET_KEY is required when demo condition filling is enabled");
  }

  const signer = secret ? Keypair.fromSecret(secret) : undefined;
  const rpcServer = new rpc.Server(rpcUrl);
  const fastoracle = new Client({
    contractId: solverNetworks.testnet.fastOracleContractId,
    networkPassphrase: solverNetworks.testnet.networkPassphrase,
    rpcUrl,
    ...(signer ? { publicKey: signer.publicKey(), signTransaction: signer } : {}),
  });
  const watched = new Map<string, WatchedRequest>();
  const tokenClients = new Map<string, Promise<TokenReadClient>>();

  let cursor: string | undefined;
  let pollInFlight = false;
  let stopped = !enabled;
  let latestLedger: number | null = null;
  let lastPollAt: string | null = null;
  let fillsSubmitted = 0;
  let errors = 0;

  const status = (): SolverWorkerStatus => ({
    listening: enabled && !stopped,
    conditionMode,
    fillEnabled,
    signerConfigured: Boolean(signer),
    allowedTargetCount: allowedTargets.size,
    watchedRequests: watched.size,
    latestLedger,
    lastPollAt,
    fillsSubmitted,
    errors,
  });

  if (!enabled) {
    console.log("Solver event listener is disabled by SOLVER_LISTENER_ENABLED=false.");
  } else {
    console.log(
      `Solver event listener starting for ${solverNetworks.testnet.fastOracleContractId}; `
      + `condition mode=${conditionMode}, fill enabled=${fillEnabled}, `
      + `allowed targets=${allowedTargets.size}, signer configured=${Boolean(signer)}.`,
    );
  }

  async function getTokenClient(asset: string): Promise<TokenReadClient> {
    let pending = tokenClients.get(asset);
    if (!pending) {
      pending = contract.Client.from<TokenReadClient>({
        contractId: asset,
        networkPassphrase: solverNetworks.testnet.networkPassphrase,
        rpcUrl,
      });
      tokenClients.set(asset, pending);
    }
    return pending;
  }

  async function readRequest(requestId: bigint): Promise<Request> {
    const response = await fastoracle.get_request({ request_id: requestId });
    const result = response.result;
    if (result.isErr()) {
      throw new Error(`get_request failed: ${result.unwrapErr().message}`);
    }
    return result.unwrap();
  }

  async function tryFill(requestId: bigint, request: Request): Promise<boolean> {
    if (request.status.tag !== "Open") {
      console.log(`Request ${requestId} is ${request.status.tag}; no fill attempted.`);
      return true;
    }
    if (BigInt(Math.floor(Date.now() / 1_000)) >= request.deadline) {
      console.log(`Request ${requestId} is past its deadline; no fill attempted.`);
      return true;
    }
    if (!allowedTargets.has(request.target)) {
      console.log(`Request ${requestId} targets a contract outside SOLVER_ALLOWED_TARGETS; skipped.`);
      return true;
    }

    const decision = evaluateCondition(request, conditionMode);
    if (decision.kind === "unsupported") {
      console.log(`Request ${requestId} not evaluated: ${decision.reason}.`);
      return true;
    }
    if (decision.kind === "not-met") {
      noteWaiting(requestId, decision.reason);
      return false;
    }
    if (!fillEnabled) {
      console.log(`Request ${requestId} condition met in ${conditionMode} mode; fill is disabled.`);
      return true;
    }
    if (!signer) {
      throw new Error("No solver signing key is configured");
    }
    if (request.execution_capital <= 0n || request.execution_capital > request.escrow_amount) {
      console.log(`Request ${requestId} has invalid execution backing; skipped.`);
      return true;
    }

    const token = await getTokenClient(request.escrow_asset);
    const tokenBalance = await token.balance({ id: signer.publicKey() });
    if (tokenBalance.result < request.execution_capital) {
      noteWaiting(requestId, "solver balance is below execution capital");
      return false;
    }

    const fillTransaction = await fastoracle.fill({
      request_id: requestId,
      solver: signer.publicKey(),
      execution_capital: request.execution_capital,
      evidence_hash: Buffer.from(decision.evidenceHash),
    });
    const simulationResult = fillTransaction.result;
    if (simulationResult.isErr()) {
      const simulationFailure = fillTransaction.simulation && "error" in fillTransaction.simulation
        ? fillTransaction.simulation.error
        : undefined;
      throw new Error(
        `fill simulation rejected: ${simulationResult.unwrapErr().message || simulationFailure || "unknown contract error"}`,
      );
    }

    const submitted = await fillTransaction.signAndSend();
    const result = submitted.result;
    if (result.isErr()) {
      const status = submitted.getTransactionResponse?.status ?? "unknown status";
      throw new Error(`fill transaction failed (${status}): ${result.unwrapErr().message || "contract returned an error"}`);
    }
    fillsSubmitted += 1;
    console.log(`Request ${requestId} filled; transaction ${submitted.sendTransactionResponse?.hash ?? "confirmed"}.`);
    return true;
  }

  async function handleWatchedRequests(): Promise<void> {
    const now = Date.now();
    for (const [id, watch] of watched) {
      if (watch.nextCheckAt > now) continue;
      const requestId = BigInt(id);
      try {
        const request = await readRequest(requestId);
        const done = await tryFill(requestId, request);
        if (done) {
          watched.delete(id);
        } else {
          watch.nextCheckAt = now + pollMs;
        }
      } catch (error) {
        errors += 1;
        watch.failures += 1;
        const retryMs = Math.min(60_000, pollMs * 2 ** Math.min(watch.failures, 4));
        watch.nextCheckAt = now + retryMs;
        console.error(`Solver could not process request ${id}; retrying later:`, safeError(error));
      }
    }
  }

  async function pollOnce(): Promise<void> {
    if (!enabled || stopped || pollInFlight) return;
    pollInFlight = true;
    lastPollAt = new Date().toISOString();
    try {
      const filter = [{ type: "contract" as const, contractIds: [solverNetworks.testnet.fastOracleContractId] }];
      let page;
      if (cursor) {
        page = await rpcServer.getEvents({ cursor, filters: filter, limit: PAGE_SIZE });
      } else {
        const latest = await rpcServer.getLatestLedger();
        latestLedger = latest.sequence;
        const startLedger = Math.max(1, latest.sequence - lookbackLedgers);
        page = await rpcServer.getEvents({ startLedger, filters: filter, limit: PAGE_SIZE });
      }

      for (const event of page.events) {
        const topics = event.topic.map(scValToNative);
        if (topics[0] !== REQUEST_EVENT || topics[1] === undefined) continue;
        const id = BigInt(String(topics[1])).toString();
        if (!watched.has(id)) {
          watched.set(id, { nextCheckAt: 0, failures: 0, lastWaitingNoticeAt: 0 });
          console.log(`Discovered FastOracle request ${id} at ledger ${event.ledger}.`);
        }
      }
      cursor = page.cursor;
      latestLedger = page.latestLedger;
      await handleWatchedRequests();
    } catch (error) {
      errors += 1;
      console.error("Solver event poll failed; it will retry:", safeError(error));
    } finally {
      pollInFlight = false;
    }
  }

  const timer = enabled ? setInterval(() => void pollOnce(), pollMs) : undefined;
  if (timer) timer.unref();
  if (enabled) void pollOnce();

  function noteWaiting(requestId: bigint, reason: string): void {
    const watch = watched.get(requestId.toString());
    if (!watch || Date.now() - watch.lastWaitingNoticeAt < 60_000) return;
    watch.lastWaitingNoticeAt = Date.now();
    console.log(`Request ${requestId} is still waiting: ${reason}.`);
  }

  return {
    status,
    stop: () => {
      stopped = true;
      if (timer) clearInterval(timer);
    },
  };
}

function positiveInteger(raw: string | undefined, fallback: number): number {
  if (raw === undefined) return fallback;
  const parsed = Number.parseInt(raw, 10);
  if (!Number.isSafeInteger(parsed) || parsed < 1) {
    throw new Error(`Expected a positive integer, received ${raw}`);
  }
  return parsed;
}

function safeError(error: unknown): string {
  if (error instanceof Error) return error.message;
  return "unknown error";
}
