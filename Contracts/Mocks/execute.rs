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
