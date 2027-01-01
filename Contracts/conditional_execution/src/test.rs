use super::*;
use condidex::{CondiDex, CondiDexClient};
use soroban_sdk::{
    testutils::{Address as _, Events as _, Ledger as _},
    token, Address, Bytes, Env,
};

#[test]
fn request_is_discoverable_solver_executes_and_is_reimbursed() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|ledger| ledger.timestamp = 100);

    let requester = Address::generate(&env);
    let solver = Address::generate(&env);
    let adjudicator = Address::generate(&env);
    let recipient = Address::generate(&env);
    let admin = Address::generate(&env);
    let token = env.register_stellar_asset_contract_v2(admin.clone());
    let token_id = token.address();
    let usdc = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let eurc = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let token_client = token::StellarAssetClient::new(&env, &token_id);
    token_client.mint(&requester, &120);
    token_client.mint(&solver, &50);

    // The target requires solver authorization and moves the solver's capital to the recipient.
    let contract_id = env.register(ConditionalExecution, ());
    let target = env.register(CondiDex, ());
    CondiDexClient::new(&env, &target).initialize(&admin, &contract_id, &token_id, &recipient);
    let client = ConditionalExecutionClient::new(&env, &contract_id);
    client.initialize(&admin);
    client.set_asset_allowed(&admin, &token_id, &true);
    client.set_asset_allowed(&admin, &usdc, &true);
    client.set_asset_allowed(&admin, &eurc, &true);
    assert!(client.is_asset_allowed(&token_id));
    assert!(client.is_asset_allowed(&usdc));
    assert!(client.is_asset_allowed(&eurc));
    assert!(!client.is_asset_allowed(&Address::generate(&env)));
    let request_id = client.request(
        &requester,
        &target,
        &Bytes::from_slice(&env, b"price >= 100"),
        &200,
        &token_id,
        &110,
        &50,
        &10,
        &adjudicator,
        &Bytes::from_slice(&env, b"transfer 50"),
    );

    assert_eq!(
        env.events()
            .all()
            .filter_by_contract(&contract_id)
            .events()
            .len(),
        1,
        "request event is published by the FastOracle contract"
    );
    assert_eq!(
        token::Client::new(&env, &token_id).balance(&contract_id),
        110
    );
    assert_eq!(client.get_request(&request_id).status, Status::Open);

    client.fill(
        &request_id,
        &solver,
        &50,
        &Bytes::from_slice(&env, b"evidence-hash"),
    );
    assert_eq!(token::Client::new(&env, &token_id).balance(&recipient), 50);
    assert_eq!(client.get_request(&request_id).status, Status::Pending);
    let execution_result = client.get_request(&request_id);
    assert_eq!(execution_result.result_recipient.unwrap(), recipient);
    assert_eq!(execution_result.amount_spent.unwrap(), 50);

    env.ledger().with_mut(|ledger| ledger.timestamp = 110);
    client.settle(&request_id, &adjudicator, &true, &10, &10);
    let token_client = token::Client::new(&env, &token_id);
    assert_eq!(
        token_client.balance(&solver),
        60,
        "solver gets capital reimbursement plus fee"
    );
    assert_eq!(
        token_client.balance(&requester),
        60,
        "unused escrow returns to requester"
    );
    assert_eq!(client.get_request(&request_id).status, Status::Settled);

    let expired_id = client.request(
        &requester,
        &target,
        &Bytes::from_slice(&env, b"price >= 100"),
        &200,
        &token_id,
        &60,
        &50,
        &10,
        &adjudicator,
        &Bytes::from_slice(&env, b"transfer 50"),
    );
    env.ledger().with_mut(|ledger| ledger.timestamp = 201);
    client.refund_expired(&expired_id, &requester);
    assert_eq!(
        token_client.balance(&requester),
        60,
        "unfilled expired request returns all escrow"
    );
}

#[test]
fn condidex_rejects_direct_execute_calls() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let solver = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
    let fastoracle = Address::generate(&env);
    let target = env.register(CondiDex, ());
    CondiDexClient::new(&env, &target)
        .mock_all_auths()
        .initialize(&admin, &fastoracle, &token_id, &recipient);

    // No FastOracle contract invocation is on this call stack, so the target's
    // `fastoracle.require_auth()` must reject it before the solver check runs.
    let result = CondiDexClient::new(&env, &target).try_execute(
        &solver,
        &10,
        &Bytes::from_slice(&env, b"direct call"),
    );
    assert!(result.is_err(), "direct target invocation must be rejected");
}
