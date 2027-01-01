use soroban_sdk::{contractevent, Address, Bytes};

#[derive(Clone)]
#[contractevent]
pub(crate) struct ConditionalExecutionRequested {
    #[topic]
    pub request_id: u64,
    #[topic]
    pub requester: Address,
    pub target: Address,
    pub condition: Bytes,
    pub deadline: u64,
    pub escrow_asset: Address,
    pub escrow_amount: i128,
    pub execution_capital: i128,
    pub max_solver_fee: i128,
    pub oracle_fee: i128,
    pub oracle_fee_asset: Address,
    pub adjudicator: Address,
    pub payload: Bytes,
}

#[derive(Clone)]
#[contractevent]
pub(crate) struct ExecutionFilled {
    #[topic]
    pub request_id: u64,
    #[topic]
    pub solver: Address,
    pub recipient: Address,
    pub amount_spent: i128,
    pub evidence_hash: Bytes,
}

#[derive(Clone)]
#[contractevent]
pub(crate) struct RequestSettled {
    #[topic]
    pub request_id: u64,
    pub accepted: bool,
}

#[derive(Clone)]
#[contractevent]
pub(crate) struct AssetApprovalUpdated {
    #[topic]
    pub asset: Address,
    pub approved: bool,
}
