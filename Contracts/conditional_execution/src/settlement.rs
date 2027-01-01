use soroban_sdk::{token, Address, Env};

use crate::{
    error::Error,
    events::RequestSettled,
    requests,
    types::{Request, Status},
};

pub fn settle(
    env: Env,
    request_id: u64,
    adjudicator: Address,
    accepted: bool,
    solver_fee: i128,
    review_period: u64,
) -> Result<(), Error> {
    let mut request = requests::load(&env, request_id)?;
    if request.adjudicator != adjudicator {
        return Err(Error::InvalidOutcome);
    }
    request.adjudicator.require_auth();
    if request.status != Status::Pending {
        return Err(Error::NotReadyToSettle);
    }
    if env.ledger().timestamp() < request.filled_at.saturating_add(review_period) {
        return Err(Error::NotReadyToSettle);
    }
    if solver_fee < 0 || solver_fee > request.max_solver_fee {
        return Err(Error::InvalidAmount);
    }
    let solver = request.solver.clone().ok_or(Error::RequestNotFound)?;
    let token = token::Client::new(&env, &request.escrow_asset);
    let contract = env.current_contract_address();

    if accepted {
        let reimbursement = request
            .execution_capital
            .checked_add(solver_fee)
            .ok_or(Error::InvalidAmount)?;
        if reimbursement > request.escrow_amount {
            return Err(Error::EscrowTooSmall);
        }
        token.transfer(&contract, &solver, &reimbursement);
        let remainder = request.escrow_amount - reimbursement;
        if remainder > 0 {
            token.transfer(&contract, &request.requester, &remainder);
        }
    } else {
        token.transfer(&contract, &request.requester, &request.escrow_amount);
    }

    request.status = Status::Settled;
    requests::save(&env, request_id, &request);
    RequestSettled {
        request_id,
        accepted,
    }
    .publish(&env);
    Ok(())
}

pub fn refund_expired(env: Env, request_id: u64, requester: Address) -> Result<(), Error> {
    requester.require_auth();
    let mut request: Request = requests::load(&env, request_id)?;
    if request.requester != requester {
        return Err(Error::WrongRequester);
    }
    if request.status != Status::Open || env.ledger().timestamp() < request.deadline {
        return Err(Error::NotReadyToSettle);
    }

    token::Client::new(&env, &request.escrow_asset).transfer(
        &env.current_contract_address(),
        &requester,
        &request.escrow_amount,
    );
    request.status = Status::Settled;
    requests::save(&env, request_id, &request);
    RequestSettled {
        request_id,
        accepted: false,
    }
    .publish(&env);
    Ok(())
}
