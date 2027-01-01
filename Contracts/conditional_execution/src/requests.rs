use soroban_sdk::{token, Address, Bytes, Env};

use crate::{
    assets,
    error::Error,
    events::ConditionalExecutionRequested,
    types::{DataKey, Request, Status},
};

#[allow(clippy::too_many_arguments)]
pub fn create(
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
    requester.require_auth();
    if !assets::is_asset_allowed(env.clone(), escrow_asset.clone()) {
        return Err(Error::UnsupportedAsset);
    }
    if escrow_amount <= 0 || execution_capital <= 0 || max_solver_fee < 0 {
        return Err(Error::InvalidAmount);
    }
    if deadline <= env.ledger().timestamp() {
        return Err(Error::RequestExpired);
    }
    let required_escrow = execution_capital
        .checked_add(max_solver_fee)
        .ok_or(Error::InvalidAmount)?;
    if escrow_amount < required_escrow {
        return Err(Error::EscrowTooSmall);
    }

    let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
    let next_id = id.checked_add(1).ok_or(Error::InvalidAmount)?;
    env.storage().instance().set(&DataKey::NextId, &next_id);
    token::Client::new(&env, &escrow_asset).transfer(
        &requester,
        &env.current_contract_address(),
        &escrow_amount,
    );

    let request = Request {
        requester: requester.clone(),
        target: target.clone(),
        condition: condition.clone(),
        deadline,
        escrow_asset: escrow_asset.clone(),
        escrow_amount,
        execution_capital,
        max_solver_fee,
        adjudicator: adjudicator.clone(),
        payload: payload.clone(),
        solver: None,
        evidence_hash: None,
        result_recipient: None,
        amount_spent: None,
        filled_at: 0,
        status: Status::Open,
    };
    save(&env, id, &request);
    ConditionalExecutionRequested {
        request_id: id,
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
    }
    .publish(&env);
    Ok(id)
}

pub fn get(env: Env, request_id: u64) -> Result<Request, Error> {
    load(&env, request_id)
}

pub(crate) fn load(env: &Env, request_id: u64) -> Result<Request, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Request(request_id))
        .ok_or(Error::RequestNotFound)
}

pub(crate) fn save(env: &Env, request_id: u64, request: &Request) {
    env.storage()
        .persistent()
        .set(&DataKey::Request(request_id), request);
}
