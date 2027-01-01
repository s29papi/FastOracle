use soroban_sdk::{contracttype, Address, Bytes};

#[derive(Clone)]
#[contracttype]
pub struct Request {
    pub requester: Address,
    pub target: Address,
    pub condition: Bytes,
    pub deadline: u64,
    pub escrow_asset: Address,
    pub escrow_amount: i128,
    pub execution_capital: i128,
    pub max_solver_fee: i128,
    pub oracle_fee_asset: Address,
    pub oracle_fee: i128,
    pub adjudicator: Address,
    pub payload: Bytes,
    pub solver: Option<Address>,
    pub evidence_hash: Option<Bytes>,
    pub result_recipient: Option<Address>,
    pub amount_spent: Option<i128>,
    pub filled_at: u64,
    pub status: Status,
    pub accepted: Option<bool>,
    pub settled_solver_fee: Option<i128>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum Status {
    Open,
    Pending,
    Settled,
}

#[contracttype]
pub(crate) enum DataKey {
    Admin,
    AllowedAsset(Address),
    OracleFeeRecipient,
    ReservedEscrow(Address),
    NextId,
    Request(u64),
}
