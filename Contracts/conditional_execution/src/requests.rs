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
    oracle_fee_asset: Address,
    oracle_fee: i128,
    adjudicator: Address,
    payload: Bytes,
) -> Result<u64, Error> {
    create_inner(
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
        false,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn create_prefunded(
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
    create_inner(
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
        true,
    )
}

#[allow(clippy::too_many_arguments)]
fn create_inner(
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
    prepaid: bool,
) -> Result<u64, Error> {
    requester.require_auth();
    if !assets::is_asset_allowed(env.clone(), escrow_asset.clone())
        || !assets::is_asset_allowed(env.clone(), oracle_fee_asset.clone())
    {
        return Err(Error::UnsupportedAsset);
    }
    if escrow_amount <= 0 || execution_capital <= 0 || max_solver_fee < 0 || oracle_fee < 0 {
        return Err(Error::InvalidAmount);
    }
    if deadline <= env.ledger().timestamp() {
        return Err(Error::RequestExpired);
    }
    if execution_capital != escrow_amount || max_solver_fee > oracle_fee {
        return Err(Error::EscrowTooSmall);
    }

    let contract = env.current_contract_address();
    reserve_asset(
        &env,
        &contract,
        &requester,
        &escrow_asset,
        escrow_amount,
        prepaid,
    )?;
    if oracle_fee > 0 {
        reserve_asset(
            &env,
            &contract,
            &requester,
            &oracle_fee_asset,
            oracle_fee,
            prepaid,
        )?;
    }

    let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
    let next_id = id.checked_add(1).ok_or(Error::InvalidAmount)?;
    env.storage().instance().set(&DataKey::NextId, &next_id);
    let request = Request {
        requester: requester.clone(),
        target: target.clone(),
        condition: condition.clone(),
        deadline,
        escrow_asset: escrow_asset.clone(),
        escrow_amount,
        execution_capital,
        max_solver_fee,
        oracle_fee_asset: oracle_fee_asset.clone(),
        oracle_fee,
        adjudicator: adjudicator.clone(),
        payload: payload.clone(),
        solver: None,
        evidence_hash: None,
        result_recipient: None,
        amount_spent: None,
        filled_at: 0,
        status: Status::Open,
        accepted: None,
        settled_solver_fee: None,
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
        oracle_fee,
        oracle_fee_asset,
        adjudicator,
        payload,
    }
    .publish(&env);
    Ok(id)
}

fn reserve_asset(
    env: &Env,
    contract: &Address,
    requester: &Address,
    asset: &Address,
    amount: i128,
    prepaid: bool,
) -> Result<(), Error> {
    let token = token::Client::new(env, asset);
    let reserved: i128 = env
        .storage()
        .instance()
        .get(&DataKey::ReservedEscrow(asset.clone()))
        .unwrap_or(0);
    let required = reserved.checked_add(amount).ok_or(Error::InvalidAmount)?;
    if prepaid {
        if token.balance(contract) < required {
            return Err(Error::InsufficientBacking);
        }
    } else {
        token.transfer(requester, contract, &amount);
    }
    env.storage()
        .instance()
        .set(&DataKey::ReservedEscrow(asset.clone()), &required);
    Ok(())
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
pub(crate) fn release_escrow(env: &Env, asset: &Address, amount: i128) -> Result<(), Error> {
    let reserved: i128 = env
        .storage()
        .instance()
        .get(&DataKey::ReservedEscrow(asset.clone()))
        .unwrap_or(0);
    let remaining = reserved
        .checked_sub(amount)
        .ok_or(Error::InsufficientBacking)?;
    env.storage()
        .instance()
        .set(&DataKey::ReservedEscrow(asset.clone()), &remaining);
    Ok(())
}
