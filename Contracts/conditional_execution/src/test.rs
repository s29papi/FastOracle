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
    token_client.mint(&solver, &110);
    token::StellarAssetClient::new(&env, &usdc).mint(&requester, &10);

    // The target requires solver authorization and moves the solver's capital to the recipient.
    let contract_id = env.register(ConditionalExecution, ());
    let target = env.register(CondiDex, ());
    CondiDexClient::new(&env, &target).initialize(
        &admin,
        &contract_id,
        &token_id,
        &usdc,
        &recipient,
    );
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
        &110,
        &10,
        &usdc,
        &10,
        &adjudicator,
        &Bytes::from_slice(&env, b"transfer 110"),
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
        &110,
        &Bytes::from_slice(&env, b"evidence-hash"),
    );
    assert_eq!(
        env.events()
            .all()
            .filter_by_contract(&target)
            .events()
            .len(),
        1,
        "CondiDex emits its execution event"
    );
    assert_eq!(token::Client::new(&env, &token_id).balance(&recipient), 110);
    assert_eq!(client.get_request(&request_id).status, Status::Pending);
    let execution_result = client.get_request(&request_id);
    assert_eq!(execution_result.result_recipient.unwrap(), recipient);
    assert_eq!(execution_result.amount_spent.unwrap(), 110);

    env.ledger().with_mut(|ledger| ledger.timestamp = 110);
    client.settle(&request_id, &adjudicator, &true, &10, &10);
    let token_client = token::Client::new(&env, &token_id);
    assert_eq!(token_client.balance(&solver), 110);
    assert_eq!(token::Client::new(&env, &usdc).balance(&solver), 10);
    assert_eq!(token_client.balance(&requester), 10);
    assert_eq!(client.get_request(&request_id).status, Status::Settled);

    let expired_id = client.request(
        &requester,
        &target,
        &Bytes::from_slice(&env, b"price >= 100"),
        &200,
        &token_id,
        &10,
        &10,
        &0,
        &usdc,
        &0,
        &adjudicator,
        &Bytes::from_slice(&env, b"transfer 10"),
    );
    env.ledger().with_mut(|ledger| ledger.timestamp = 201);
    client.refund_expired(&expired_id, &requester);
    assert_eq!(
        token_client.balance(&requester),
        10,
        "unfilled expired request returns all escrow"
    );
}

#[test]
fn condidex_rejects_direct_execute_calls() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let solver = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_id = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let fastoracle = Address::generate(&env);
    let target = env.register(CondiDex, ());
    CondiDexClient::new(&env, &target)
        .mock_all_auths()
        .initialize(&admin, &fastoracle, &token_id, &token_id, &recipient);

    // No FastOracle contract invocation is on this call stack, so the target's
    // `fastoracle.require_auth()` must reject it before the solver check runs.
    let result = CondiDexClient::new(&env, &target).try_execute(
        &solver,
        &10,
        &Bytes::from_slice(&env, b"direct call"),
    );
    assert!(result.is_err(), "direct target invocation must be rejected");
}

#[test]
fn create_order_registers_fastoracle_request_in_same_call_and_settles() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|ledger| ledger.timestamp = 100);
    let admin = Address::generate(&env);
    let requester = Address::generate(&env);
    let solver = Address::generate(&env);
    let adjudicator = Address::generate(&env);
    let recipient = Address::generate(&env);
    let asset = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let usdc = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let trade = token::StellarAssetClient::new(&env, &asset);
    let fee = token::StellarAssetClient::new(&env, &usdc);
    trade.mint(&requester, &3_000_000);
    trade.mint(&solver, &2_000_000);
    fee.mint(&requester, &45_000);

    let fastoracle_id = env.register(ConditionalExecution, ());
    let fastoracle = ConditionalExecutionClient::new(&env, &fastoracle_id);
    fastoracle.initialize(&admin);
    fastoracle.set_asset_allowed(&admin, &asset, &true);
    fastoracle.set_asset_allowed(&admin, &usdc, &true);
    let condidex_id = env.register(CondiDex, ());
    let condidex = CondiDexClient::new(&env, &condidex_id);
    condidex.initialize(&admin, &fastoracle_id, &asset, &usdc, &recipient);

    let original_trade_balance = trade.balance(&requester);
    let original_fee_balance = fee.balance(&requester);
    let fo_events_before = env
        .events()
        .all()
        .filter_by_contract(&fastoracle_id)
        .events()
        .len();
    let order_id = condidex.create_order(
        &requester,
        &Bytes::from_slice(&env, b"price >= 100"),
        &200,
        &Bytes::from_slice(&env, b"execute swap"),
        &1_000_000,
        &10_000,
        &5_000,
        &5_000,
        &adjudicator,
    );

    // One requester call transfers the full escrow and FastOracle fee and emits the
    // FastOracle discovery event. The request starts Open (available to fill), not Pending.
    assert_eq!(
        env.events()
            .all()
            .filter_by_contract(&fastoracle_id)
            .events()
            .len(),
        fo_events_before + 1
    );
    let order = condidex.get_order(&order_id);
    let request_id = order.fastoracle_request_id;
    let request = fastoracle.get_request(&request_id);
    assert_eq!(request.requester, condidex_id);
    assert_eq!(request.target, condidex_id);
    assert_eq!(request.status, Status::Open);
    assert_eq!(request.escrow_amount, 1_000_000);
    assert_eq!(request.execution_capital, 1_000_000);
    assert_eq!(request.max_solver_fee, 5_000);
    assert_eq!(request.oracle_fee_asset, usdc);
    assert_eq!(request.oracle_fee, 5_000);
    assert_eq!(
        trade.balance(&requester),
        original_trade_balance - 1_000_000
    );
    assert_eq!(fee.balance(&requester), original_fee_balance - 15_000);
    assert_eq!(trade.balance(&condidex_id), 0);
    assert_eq!(fee.balance(&condidex_id), 10_000);
    assert_eq!(trade.balance(&fastoracle_id), 1_000_000);
    assert_eq!(fee.balance(&fastoracle_id), 5_000);

    fastoracle.fill(
        &request_id,
        &solver,
        &1_000_000,
        &Bytes::from_slice(&env, b"evidence"),
    );
    assert_eq!(fastoracle.get_request(&request_id).status, Status::Pending);
    fastoracle.settle(&request_id, &adjudicator, &true, &4_000, &0);
    assert_eq!(trade.balance(&solver), 2_000_000);
    assert_eq!(trade.balance(&recipient), 1_000_000);
    assert_eq!(fee.balance(&solver), 4_000);
    assert_eq!(fee.balance(&admin), 1_000);
    condidex.finalize_order(&order_id);
    assert_eq!(
        trade.balance(&requester),
        original_trade_balance - 1_000_000
    );
    assert_eq!(fee.balance(&requester), original_fee_balance - 15_000);
    assert_eq!(fee.balance(&condidex_id), 10_000);

    let rejected = condidex.create_order(
        &requester,
        &Bytes::from_slice(&env, b"price <= 90"),
        &300,
        &Bytes::from_slice(&env, b"alternate swap"),
        &500_000,
        &7_000,
        &3_000,
        &3_000,
        &adjudicator,
    );
    let rejected_order = condidex.get_order(&rejected);
    let rejected_request = rejected_order.fastoracle_request_id;
    assert_eq!(
        fastoracle.get_request(&rejected_request).status,
        Status::Open
    );
    fastoracle.fill(
        &rejected_request,
        &solver,
        &500_000,
        &Bytes::from_slice(&env, b"bad evidence"),
    );
    fastoracle.settle(&rejected_request, &adjudicator, &false, &0, &0);
    condidex.finalize_order(&rejected);
    assert_eq!(
        trade.balance(&requester),
        original_trade_balance - 1_000_000
    );
    assert_eq!(
        fee.balance(&requester),
        original_fee_balance - 15_000 - 7_000
    );
    assert_eq!(fee.balance(&condidex_id), 17_000);

    let expired = condidex.create_order(
        &requester,
        &Bytes::from_slice(&env, b"price >= 120"),
        &400,
        &Bytes::from_slice(&env, b"later threshold"),
        &300_000,
        &2_000,
        &1_000,
        &1_000,
        &adjudicator,
    );
    let expired_request = condidex.get_order(&expired).fastoracle_request_id;
    env.ledger().with_mut(|ledger| ledger.timestamp = 401);
    condidex.refund_expired_order(&expired);
    condidex.finalize_order(&expired);
    assert_eq!(trade.balance(&fastoracle_id), 0);
    assert_eq!(fee.balance(&fastoracle_id), 0);
    assert_eq!(
        trade.balance(&requester),
        original_trade_balance - 1_000_000
    );
    assert_eq!(
        fee.balance(&requester),
        original_fee_balance - 15_000 - 7_000 - 2_000
    );
    assert_eq!(fastoracle.settlement_outcome(&expired_request), Some(false));
}
