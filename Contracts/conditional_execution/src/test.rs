use super::*;
use soroban_sdk::{
    contract, contractimpl,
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
    let target = env.register(TargetMock, ());
    TargetMockClient::new(&env, &target).init(&token_id, &recipient);
    let contract_id = env.register(ConditionalExecution, ());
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

#[contract]
struct TargetMock;

#[contractimpl]
impl TargetMock {
    pub fn init(env: Env, token_address: Address, recipient: Address) {
        env.storage()
            .instance()
            .set(&TargetKey::Config, &(token_address, recipient));
    }

    pub fn execute(env: Env, solver: Address, execution_capital: i128, payload: Bytes) {
        let (token_address, recipient): (Address, Address) =
            env.storage().instance().get(&TargetKey::Config).unwrap();
        solver.require_auth();
        token::Client::new(&env, &token_address).transfer(&solver, &recipient, &execution_capital);
        let _ = payload;
    }
}

#[soroban_sdk::contracttype]
enum TargetKey {
    Config,
}
