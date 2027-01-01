use soroban_sdk::{contractclient, contracttype, Address, Bytes, Env};

/// Receipt returned by a target after its synchronous execution completes.
#[derive(Clone)]
#[contracttype]
pub struct ExecutionResult {
    pub recipient: Address,
    pub amount_spent: i128,
}

/// Require the configured FastOracle contract to be the direct caller.
///
/// Every target must store its FastOracle contract ID during initialization and invoke this
/// guard before performing any execution. Soroban automatically authorizes a contract address
/// when that contract is the immediate caller; a wallet or unrelated contract cannot satisfy it.
pub fn require_fastoracle(fastoracle: &Address) {
    fastoracle.require_auth();
}

/// Every contract used as a FastOracle target must expose this entrypoint and return shape.
/// Implementations must call `require_fastoracle` before using solver funds or changing state.
#[contractclient(name = "ExecuteClient")]
pub trait Execute {
    fn execute(
        env: Env,
        solver: Address,
        execution_capital: i128,
        payload: Bytes,
    ) -> ExecutionResult;
}

/// Values FastOracle reports to CondiDex after settlement. `solver_fee` uses
/// `oracle_fee_asset`; `execution_capital` uses the trade escrow asset.
#[derive(Clone)]
#[contracttype]
pub struct FastOracleSettlement {
    pub accepted: bool,
    pub escrow_amount: i128,
    pub execution_capital: i128,
    pub solver_fee: i128,
    pub oracle_fee_asset: Address,
    pub oracle_fee: i128,
}

#[contractclient(name = "FastOracleClient")]
pub trait FastOracle {
    fn request_prefunded(
        env: Env,
        funder: Address,
        target: Address,
        condition: Bytes,
        deadline: u64,
        escrow_asset: Address,
        escrow_amount: i128,
        execution_capital: i128,
        max_solver_fee: i128,
        oracle_fee_asset: Address,
        oracle_fee: i128,
        adjudicator: Address,
        payload: Bytes,
    ) -> u64;

    fn settlement_outcome(env: Env, request_id: u64) -> Option<bool>;

    fn settlement_details(env: Env, request_id: u64) -> Option<FastOracleSettlement>;

    fn refund_expired(env: Env, request_id: u64, requester: Address);
}
