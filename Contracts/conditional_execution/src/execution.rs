use soroban_sdk::{Address, Bytes, Env};

use crate::{
    error::Error, events::ExecutionFilled, execute::ExecuteClient, requests, types::Status,
};

pub fn fill(
    env: Env,
    request_id: u64,
    solver: Address,
    execution_capital: i128,
    evidence_hash: Bytes,
) -> Result<(), Error> {
    solver.require_auth();
    let mut request = requests::load(&env, request_id)?;
    if request.status != Status::Open {
        return Err(Error::AlreadyFilled);
    }
    if env.ledger().timestamp() >= request.deadline {
        return Err(Error::RequestExpired);
    }
    if execution_capital != request.execution_capital {
        return Err(Error::InvalidAmount);
    }

    let execution_result = ExecuteClient::new(&env, &request.target).execute(
        &solver,
        &execution_capital,
        &request.payload,
    );
    if execution_result.amount_spent != request.execution_capital {
        return Err(Error::InvalidAmount);
    }

    request.solver = Some(solver.clone());
    request.evidence_hash = Some(evidence_hash.clone());
    request.result_recipient = Some(execution_result.recipient.clone());
    request.amount_spent = Some(execution_result.amount_spent);
    request.filled_at = env.ledger().timestamp();
    request.status = Status::Pending;
    requests::save(&env, request_id, &request);
    ExecutionFilled {
        request_id,
        solver,
        recipient: execution_result.recipient,
        amount_spent: execution_result.amount_spent,
        evidence_hash,
    }
    .publish(&env);
    Ok(())
}
