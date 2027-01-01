import { createHash } from "node:crypto";
import type { Request } from "@fastoracle/contract-bindings";

export type ConditionDecision =
  | { kind: "met"; evidenceHash: Buffer }
  | { kind: "not-met"; reason: string }
  | { kind: "unsupported"; reason: string };

/**
 * The current contract stores condition bytes but defines no shared condition protocol.
 * This adapter intentionally supports only an explicitly selected, simulated demo format.
 */
export function evaluateCondition(request: Request, mode: string): ConditionDecision {
  if (mode !== "demo-v1") {
    return { kind: "unsupported", reason: "no condition evaluator is configured" };
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(Buffer.from(request.condition).toString("utf8"));
  } catch {
    return { kind: "unsupported", reason: "condition is not demo-v1 JSON" };
  }

  if (!isDemoCondition(parsed)) {
    return { kind: "unsupported", reason: "condition does not match the demo-v1 schema" };
  }
  if (!parsed.met) {
    return { kind: "not-met", reason: "demo condition is marked false" };
  }

  return {
    kind: "met",
    evidenceHash: createHash("sha256").update(parsed.evidence, "utf8").digest(),
  };
}

interface DemoCondition {
  schema: "fastoracle.demo.condition.v1";
  met: boolean;
  evidence: string;
}

function isDemoCondition(value: unknown): value is DemoCondition {
  if (typeof value !== "object" || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return candidate.schema === "fastoracle.demo.condition.v1"
    && typeof candidate.met === "boolean"
    && typeof candidate.evidence === "string"
    && candidate.evidence.length > 0;
}
