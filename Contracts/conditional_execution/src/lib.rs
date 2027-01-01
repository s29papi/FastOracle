#![no_std]

mod assets;
mod error;
mod events;
#[path = "../../Mocks/execute.rs"]
mod execute;
mod execution;
mod requests;
mod settlement;
mod types;

pub use error::Error;
pub use execute::{
    require_fastoracle, Execute, ExecuteClient, ExecutionResult, FastOracle, FastOracleClient,
    FastOracleSettlement,
};
pub use types::{Request, Status};

use soroban_sdk::{contract, contractimpl, Address, Bytes, Env};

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
        oracle_fee_asset: Address,
        oracle_fee: i128,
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
            oracle_fee_asset,
            oracle_fee,
            adjudicator,
            payload,
        )
    }

    /// Create a FastOracle request backed by funds the authenticated funder already deposited.
    /// `escrow_amount` is the full solver-funded trade value; `max_solver_fee` is denominated
    /// in `oracle_fee_asset` and reserved from `oracle_fee`, not deducted from trade backing.
    #[allow(clippy::too_many_arguments)]
    pub fn request_prefunded(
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
    ) -> Result<u64, Error> {
        requests::create_prefunded(
            env,
            funder,
            target,
            condition,
            deadline,
            escrow_asset,
            escrow_amount,
            execution_capital,
            max_solver_fee,
            oracle_fee_asset,
            oracle_fee,
            adjudicator,
            payload,
        )
    }

    pub fn settlement_outcome(env: Env, request_id: u64) -> Option<bool> {
        requests::get(env, request_id)
            .ok()
            .and_then(|request| request.accepted)
    }

    pub fn settlement_details(env: Env, request_id: u64) -> Option<crate::FastOracleSettlement> {
        requests::get(env, request_id).ok().and_then(|request| {
            request
                .accepted
                .map(|accepted| crate::FastOracleSettlement {
                    accepted,
                    escrow_amount: request.escrow_amount,
                    execution_capital: request.execution_capital,
                    solver_fee: request.settled_solver_fee.unwrap_or(0),
                    oracle_fee_asset: request.oracle_fee_asset,
                    oracle_fee: request.oracle_fee,
                })
        })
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
