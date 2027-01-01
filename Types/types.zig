/// A public request for a solver to conditionally execute a contract call.
/// The requester escrows settlement funds when publishing the request. A solver
/// evaluates the condition and fronts the capital required by the target call.
pub const conditionalExecutionReq = struct {
    requester: []const u8,
    escrow_asset: []const u8,
    escrow_amount: u256,
    condition: []const u8,
    condition_deadline: u64,
    target_contract: []const u8,
    function_selector: [4]u8,
    calldata: []const u8,
    execution_value: u256,
    max_solver_fee: u256,
};
