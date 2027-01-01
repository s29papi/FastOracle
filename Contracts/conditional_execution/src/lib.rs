#![no_std]

mod assets;
mod error;
mod events;
mod execution;
mod requests;
mod settlement;
mod types;

pub use error::Error;
pub use types::{Request, Status};

use soroban_sdk::{contract, contractclient, contractimpl, Address, Bytes, Env};

#[contractclient(name = "TargetClient")]
pub trait Target {
    fn execute(env: Env, solver: Address, execution_capital: i128, payload: Bytes);
}

#[contract]
pub struct ConditionalExecution;

#[contractimpl]
impl ConditionalExecution {
    pub fn initialize(env: Env, admin: Address) -> Result<(), Error> {
        assets::initialize(env, admin)
    }

    pub fn set_asset_allowed(
        env: Env,
        admin: Address,
        asset: Address,
        approved: bool,
    ) -> Result<(), Error> {
        assets::set_asset_allowed(env, admin, asset, approved)
    }

    pub fn is_asset_allowed(env: Env, asset: Address) -> bool {
        assets::is_asset_allowed(env, asset)
    }

    pub fn request(
        env: Env,
        requester: Address,
        target: Address,
        condition: Bytes,
        deadline: u64,
        escrow_asset: Address,
        escrow_amount: i128,
        execution_capital: i128,
        max_solver_fee: i128,
        adjudicator: Address,
        payload: Bytes,
    ) -> Result<u64, Error> {
        requests::create(
            env,
            requester,
            target,
            condition,
            deadline,
            escrow_asset,
            escrow_amount,
            execution_capital,
            max_solver_fee,
            adjudicator,
            payload,
        )
    }

    pub fn fill(
        env: Env,
        request_id: u64,
        solver: Address,
        execution_capital: i128,
        evidence_hash: Bytes,
    ) -> Result<(), Error> {
        execution::fill(env, request_id, solver, execution_capital, evidence_hash)
    }

    pub fn settle(
        env: Env,
        request_id: u64,
        adjudicator: Address,
        accepted: bool,
        solver_fee: i128,
        review_period: u64,
    ) -> Result<(), Error> {
        settlement::settle(
            env,
            request_id,
            adjudicator,
            accepted,
            solver_fee,
            review_period,
        )
    }

    pub fn refund_expired(env: Env, request_id: u64, requester: Address) -> Result<(), Error> {
        settlement::refund_expired(env, request_id, requester)
    }

    pub fn get_request(env: Env, request_id: u64) -> Result<Request, Error> {
        requests::get(env, request_id)
    }
}

#[cfg(test)]
mod test;
