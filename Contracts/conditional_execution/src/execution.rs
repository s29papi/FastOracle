use soroban_sdk::{Address, Bytes, Env};

use crate::{error::Error, events::ExecutionFilled, requests, types::Status, TargetClient};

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

    TargetClient::new(&env, &request.target).execute(&solver, &execution_capital, &request.payload);

    request.solver = Some(solver.clone());
    request.evidence_hash = Some(evidence_hash.clone());
    request.filled_at = env.ledger().timestamp();
    request.status = Status::Pending;
    requests::save(&env, request_id, &request);
    ExecutionFilled {
        request_id,
        solver,
        evidence_hash,
    }
    .publish(&env);
    Ok(())
}
