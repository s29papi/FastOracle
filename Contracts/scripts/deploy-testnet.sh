#!/usr/bin/env bash
set -Eeuo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
CONTRACTS_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"
REPO_DIR="$(cd -- "$CONTRACTS_DIR/.." && pwd)"
SOLVER_NETWORK_CONFIG="$REPO_DIR/Solver/src/network-config.ts"
CLI="${STELLAR_CLI:-stellar}"
NETWORK="${STELLAR_NETWORK_NAME:-testnet}"
DEPLOYER="${STELLAR_DEPLOYER:-deployer}"
ADMIN="${FASTORACLE_ADMIN:-fastoracle-admin}"
STAMP="$(date -u +%Y%m%d%H%M%S)"
FASTORACLE_ALIAS="fastoracle-${NETWORK}-${STAMP}"
CONDIDEX_ALIAS="condidex-${NETWORK}-${STAMP}"
TARGET_ASSET=""
FEE_ASSET=""
RECIPIENT=""
ALLOW_ASSETS=()

usage() {
    cat <<'USAGE'
Usage:
  deploy-testnet.sh --target-asset <contract-address> --fee-asset <usdc-contract-address> --recipient <address> \
    [--allow-asset <contract-address>]...

Deploys FastOracle first, initializes and verifies it on-chain, then deploys
CondiDex and initializes it with that exact FastOracle contract address.

Options:
  --target-asset ADDRESS  Token contract CondiDex transfers from each solver
  --fee-asset ADDRESS     USDC contract used for explicit order fee amounts
  --recipient ADDRESS     Address that CondiDex pays
  --allow-asset ADDRESS   Additional FastOracle escrow token (repeatable)
  -h, --help              Show this help

The FastOracle address is also added to the allowlist. CLI identities default
to `deployer` and `fastoracle-admin`; set STELLAR_DEPLOYER and FASTORACLE_ADMIN
to override them. The Stellar CLI must already have a `testnet` network and
those identities configured.
USAGE
}

while (($#)); do
    case "$1" in
        --target-asset)
            (($# >= 2)) || { echo "missing value for --target-asset" >&2; exit 2; }
            TARGET_ASSET="$2"
            shift 2
            ;;
        --recipient)
            (($# >= 2)) || { echo "missing value for --recipient" >&2; exit 2; }
            RECIPIENT="$2"
            shift 2
            ;;
        --fee-asset)
            (($# >= 2)) || { echo "missing value for --fee-asset" >&2; exit 2; }
            FEE_ASSET="$2"
            shift 2
            ;;
        --allow-asset)
            (($# >= 2)) || { echo "missing value for --allow-asset" >&2; exit 2; }
            ALLOW_ASSETS+=("$2")
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "unknown option: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

if [[ -z "$TARGET_ASSET" || -z "$FEE_ASSET" || -z "$RECIPIENT" ]]; then
    echo "--target-asset, --fee-asset, and --recipient are required" >&2
    usage >&2
    exit 2
fi
command -v "$CLI" >/dev/null 2>&1 || {
    echo "Stellar CLI not found: $CLI (set STELLAR_CLI to its executable path)" >&2
    exit 127
}
[[ -f "$SOLVER_NETWORK_CONFIG" ]] || {
    echo "Solver network config not found: $SOLVER_NETWORK_CONFIG" >&2
    exit 1
}

ALLOW_ASSETS+=("$TARGET_ASSET")
ALLOW_ASSETS+=("$FEE_ASSET")

echo "Building production Wasm contracts..."
"$CLI" contract build --manifest-path "$CONTRACTS_DIR/Cargo.toml"

echo "Deploying FastOracle as $FASTORACLE_ALIAS from $DEPLOYER..."
"$CLI" contract deploy \
    --network "$NETWORK" \
    --source-account "$DEPLOYER" \
    --wasm "$CONTRACTS_DIR/target/wasm32v1-none/release/conditional_execution.wasm" \
    --alias "$FASTORACLE_ALIAS"

echo "Initializing FastOracle as $ADMIN..."
"$CLI" contract invoke \
    --network "$NETWORK" \
    --source-account "$ADMIN" \
    --contract-id "$FASTORACLE_ALIAS" \
    -- initialize --admin "$ADMIN"

declare -A SEEN_ASSETS=()
for asset in "${ALLOW_ASSETS[@]}"; do
    [[ -z "${SEEN_ASSETS[$asset]:-}" ]] || continue
    SEEN_ASSETS[$asset]=1
    echo "Allowing FastOracle escrow token $asset..."
    "$CLI" contract invoke \
        --network "$NETWORK" \
        --source-account "$ADMIN" \
        --contract-id "$FASTORACLE_ALIAS" \
        -- set_asset_allowed --admin "$ADMIN" --asset "$asset" --approved true

    echo "Verifying FastOracle and allowlist state on-chain for $asset..."
    allowed="$("$CLI" contract invoke \
        --network "$NETWORK" \
        --source-account "$DEPLOYER" \
        --contract-id "$FASTORACLE_ALIAS" \
        --send no \
        -- is_asset_allowed --asset "$asset")"
    if [[ "$allowed" != *true* ]]; then
        echo "FastOracle deployment/initialization is not confirmed for $asset: $allowed" >&2
        exit 1
    fi
done

echo "FastOracle is confirmed on-chain. Deploying CondiDex as $CONDIDEX_ALIAS..."
"$CLI" contract deploy \
    --network "$NETWORK" \
    --source-account "$DEPLOYER" \
    --wasm "$CONTRACTS_DIR/target/wasm32v1-none/release/condidex.wasm" \
    --alias "$CONDIDEX_ALIAS"

echo "Initializing CondiDex with FastOracle $FASTORACLE_ALIAS..."
"$CLI" contract invoke \
    --network "$NETWORK" \
    --source-account "$ADMIN" \
    --contract-id "$CONDIDEX_ALIAS" \
    -- initialize \
       --admin "$ADMIN" \
       --fastoracle "$FASTORACLE_ALIAS" \
       --asset "$TARGET_ASSET" \
       --fee_asset "$FEE_ASSET" \
       --recipient "$RECIPIENT"

FASTORACLE_ID="$("$CLI" contract alias show "$FASTORACLE_ALIAS")"
CONDIDEX_ID="$("$CLI" contract alias show "$CONDIDEX_ALIAS")"
if [[ ! "$FASTORACLE_ID" =~ ^C[A-Z2-7]{55}$ || ! "$CONDIDEX_ID" =~ ^C[A-Z2-7]{55}$ ]]; then
    echo "Could not resolve the newly deployed contract IDs; solver config was not updated." >&2
    exit 1
fi

CONFIG_TMP="${SOLVER_NETWORK_CONFIG}.tmp.$$"
trap 'rm -f "$CONFIG_TMP"' EXIT
cat > "$CONFIG_TMP" <<EOF
export const solverNetworks = {
  testnet: {
    rpcUrl: "https://soroban-testnet.stellar.org",
    networkPassphrase: "Test SDF Network ; September 2015",
    fastOracleContractId: "$FASTORACLE_ID",
    allowedTargetIds: [
      "$CONDIDEX_ID",
    ],
  },
} as const;
EOF
mv "$CONFIG_TMP" "$SOLVER_NETWORK_CONFIG"
trap - EXIT

echo "Deployment sequence completed. Both deploy/invoke commands were confirmed by Stellar RPC."
echo "FastOracle alias: $FASTORACLE_ALIAS"
echo "FastOracle address: $FASTORACLE_ID"
echo "CondiDex alias:   $CONDIDEX_ALIAS"
echo "CondiDex address: $CONDIDEX_ID"
echo "Updated Solver network config: $SOLVER_NETWORK_CONFIG"
echo "Configured CondiDex target asset: $TARGET_ASSET"
echo "Configured recipient:             $RECIPIENT"
echo "Configured fee asset (USDC):       $FEE_ASSET"
