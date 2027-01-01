import { Client } from "@fastoracle/contract-bindings";
import { solverNetworks } from "./network-config.js";

const xlmSac = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC";
const rpcUrl = process.env.STELLAR_RPC_URL ?? "https://soroban-testnet.stellar.org";

async function main(): Promise<void> {
  const client = new Client({
    contractId: solverNetworks.testnet.fastOracleContractId,
    networkPassphrase: solverNetworks.testnet.networkPassphrase,
    rpcUrl,
  });

  const response = await client.is_asset_allowed({ asset: xlmSac });
  const allowed = response.result;

  if (allowed !== true) {
    throw new Error(`Expected the XLM SAC to be allowlisted; received ${String(allowed)}`);
  }

  console.log(`FastOracle Testnet binding call succeeded: XLM SAC ${xlmSac} is allowlisted.`);
  console.log(`Contract: ${solverNetworks.testnet.fastOracleContractId}`);
}

main().catch((error: unknown) => {
  console.error("FastOracle Testnet binding call failed:", error);
  process.exitCode = 1;
});
