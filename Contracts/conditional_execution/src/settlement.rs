use soroban_sdk::{token, Address, Env};

use crate::{
    assets,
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
        if request.execution_capital > request.escrow_amount || solver_fee > request.oracle_fee {
            return Err(Error::EscrowTooSmall);
        }
        token.transfer(&contract, &solver, &request.execution_capital);
        if solver_fee > 0 {
            token::Client::new(&env, &request.oracle_fee_asset).transfer(
                &contract,
                &solver,
                &solver_fee,
            );
        }
        let oracle_fee_remainder = request.oracle_fee - solver_fee;
        if oracle_fee_remainder > 0 {
            let oracle_fee_recipient = assets::oracle_fee_recipient(&env)?;
            token::Client::new(&env, &request.oracle_fee_asset).transfer(
                &contract,
                &oracle_fee_recipient,
                &oracle_fee_remainder,
            );
        }
        let requester_remainder = request.escrow_amount - request.execution_capital;
        if requester_remainder > 0 {
            token.transfer(&contract, &request.requester, &requester_remainder);
        }
    } else {
        token.transfer(&contract, &request.requester, &request.escrow_amount);
    }

    request.status = Status::Settled;
    request.accepted = Some(accepted);
    request.settled_solver_fee = Some(if accepted { solver_fee } else { 0 });
    requests::save(&env, request_id, &request);
    requests::release_escrow(&env, &request.escrow_asset, request.escrow_amount)?;
    if request.oracle_fee > 0 {
        requests::release_escrow(&env, &request.oracle_fee_asset, request.oracle_fee)?;
        if !accepted {
            token::Client::new(&env, &request.oracle_fee_asset).transfer(
                &contract,
                &request.requester,
                &request.oracle_fee,
            );
        }
    }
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
    request.accepted = Some(false);
    requests::save(&env, request_id, &request);
    requests::release_escrow(&env, &request.escrow_asset, request.escrow_amount)?;
    if request.oracle_fee > 0 {
        requests::release_escrow(&env, &request.oracle_fee_asset, request.oracle_fee)?;
        token::Client::new(&env, &request.oracle_fee_asset).transfer(
            &env.current_contract_address(),
            &requester,
            &request.oracle_fee,
        );
    }
    RequestSettled {
        request_id,
        accepted: false,
    }
    .publish(&env);
    Ok(())
}
