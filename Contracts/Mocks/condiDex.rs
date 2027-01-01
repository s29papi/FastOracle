use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Bytes, Env,
};

use crate::{require_fastoracle, ExecutionResult, FastOracleClient};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum CondiDexError {
    AlreadyInitialized = 1,
    InvalidAmount = 2,
    InvalidDeadline = 3,
    OrderNotFound = 4,
    NotAdmin = 5,
    FastOracleNotSettled = 6,
    AlreadyFinalized = 7,
}

#[contract]
pub struct CondiDex;

/// Amounts are committed in the request transaction; no separate signed fee payload is used.
#[derive(Clone)]
#[contracttype]
pub struct ConditionalOrder {
    pub requester: Address,
    pub condition: Bytes,
    pub deadline: u64,
    pub payload: Bytes,
    pub order_amount: i128,
    pub condidex_fee_usdc: i128,
    pub fastoracle_fee_usdc: i128,
    pub execution_capital: i128,
    pub max_solver_fee: i128,
    pub fastoracle_request_id: u64,
    pub finalized: Option<bool>,
}

#[derive(Clone)]
#[contractevent(topics = ["condidex", "conditional_order_posted"])]
pub struct ConditionalOrderPosted {
    #[topic]
    pub order_id: u64,
    #[topic]
    pub requester: Address,
    pub condition: Bytes,
    pub deadline: u64,
    pub payload: Bytes,
    pub order_amount: i128,
    pub condidex_fee_usdc: i128,
    pub fastoracle_fee_usdc: i128,
    pub fastoracle_request_id: u64,
}

#[derive(Clone)]
#[contractevent]
pub struct ConditionalOrderFinalized {
    #[topic]
    pub order_id: u64,
    pub accepted: bool,
    pub trade_refund: i128,
    pub fastoracle_fee_refund_usdc: i128,
}

#[derive(Clone)]
#[contractevent]
pub struct CondiDexExecution {
    #[topic]
    pub solver: Address,
    #[topic]
    pub recipient: Address,
    pub execution_capital: i128,
    pub payload: Bytes,
}

#[contracttype]
enum DataKey {
    Admin,
    FastOracle,
    Asset,
    FeeAsset,
    Recipient,
    NextOrderId,
    Order(u64),
}

#[contractimpl]
impl CondiDex {
    pub fn initialize(
        env: Env,
        admin: Address,
        fastoracle: Address,
        asset: Address,
        fee_asset: Address,
        recipient: Address,
    ) -> Result<(), CondiDexError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(CondiDexError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::FastOracle, &fastoracle);
        env.storage().instance().set(&DataKey::Asset, &asset);
        env.storage().instance().set(&DataKey::FeeAsset, &fee_asset);
        env.storage()
            .instance()
            .set(&DataKey::Recipient, &recipient);
        Ok(())
    }

    /// Collect trade backing and both USDC fee amounts in one atomic requester call.
    /// The solver fee reserve is part of the FastOracle USDC amount, not the trade escrow.
    pub fn create_order(
        env: Env,
        requester: Address,
        condition: Bytes,
        deadline: u64,
        payload: Bytes,
        order_amount: i128,
        condidex_fee_usdc: i128,
        fastoracle_fee_usdc: i128,
        max_solver_fee: i128,
        adjudicator: Address,
    ) -> Result<u64, CondiDexError> {
        requester.require_auth();
        if deadline <= env.ledger().timestamp() {
            return Err(CondiDexError::InvalidDeadline);
        }
        if order_amount <= 0
            || condidex_fee_usdc < 0
            || fastoracle_fee_usdc < 0
            || max_solver_fee < 0
        {
            return Err(CondiDexError::InvalidAmount);
        }
        if fastoracle_fee_usdc < max_solver_fee {
            return Err(CondiDexError::InvalidAmount);
        }
        let execution_capital = order_amount;
        let condidex_id = env.current_contract_address();
        let asset: Address = env.storage().instance().get(&DataKey::Asset).unwrap();
        let fee_asset: Address = env.storage().instance().get(&DataKey::FeeAsset).unwrap();
        let fastoracle: Address = env.storage().instance().get(&DataKey::FastOracle).unwrap();
        token::Client::new(&env, &asset).transfer(&requester, &condidex_id, &order_amount);
        let total_fee = condidex_fee_usdc
            .checked_add(fastoracle_fee_usdc)
            .ok_or(CondiDexError::InvalidAmount)?;
        if total_fee > 0 {
            token::Client::new(&env, &fee_asset).transfer(&requester, &condidex_id, &total_fee);
        }
        token::Client::new(&env, &asset).transfer(&condidex_id, &fastoracle, &order_amount);
        if fastoracle_fee_usdc > 0 {
            token::Client::new(&env, &fee_asset).transfer(
                &condidex_id,
                &fastoracle,
                &fastoracle_fee_usdc,
            );
        }
        // This nested call emits FastOracle's discoverable request event in the same
        // transaction that collects the order. If it fails, all transfers roll back.
        let fastoracle_request_id = FastOracleClient::new(&env, &fastoracle).request_prefunded(
            &condidex_id,
            &condidex_id,
            &condition,
            &deadline,
            &asset,
            &order_amount,
            &execution_capital,
            &max_solver_fee,
            &fee_asset,
            &fastoracle_fee_usdc,
            &adjudicator,
            &payload,
        );
        let order_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextOrderId)
            .unwrap_or(0);
        let next_id = order_id
            .checked_add(1)
            .ok_or(CondiDexError::InvalidAmount)?;
        env.storage()
            .instance()
            .set(&DataKey::NextOrderId, &next_id);
        let order = ConditionalOrder {
            requester: requester.clone(),
            condition: condition.clone(),
            deadline,
            payload: payload.clone(),
            order_amount,
            condidex_fee_usdc,
            fastoracle_fee_usdc,
            execution_capital,
            max_solver_fee,
            fastoracle_request_id,
            finalized: None,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Order(order_id), &order);
        ConditionalOrderPosted {
            order_id,
            requester,
            condition,
            deadline,
            payload,
            order_amount,
            condidex_fee_usdc,
            fastoracle_fee_usdc,
            fastoracle_request_id,
        }
        .publish(&env);
        Ok(order_id)
    }

    pub fn get_order(env: Env, order_id: u64) -> Result<ConditionalOrder, CondiDexError> {
        env.storage()
            .persistent()
            .get(&DataKey::Order(order_id))
            .ok_or(CondiDexError::OrderNotFound)
    }

    /// FastOracle returns unused order backing to CondiDex. CondiDex returns the remaining
    /// principal to the requester; the CondiDex USDC fee is retained, while an unspent
    /// FastOracle fee is returned after a rejected/expired outcome.
    pub fn finalize_order(env: Env, order_id: u64) -> Result<(), CondiDexError> {
        let mut order: ConditionalOrder = env
            .storage()
            .persistent()
            .get(&DataKey::Order(order_id))
            .ok_or(CondiDexError::OrderNotFound)?;
        if order.finalized.is_some() {
            return Err(CondiDexError::AlreadyFinalized);
        }
        let request_id = order.fastoracle_request_id;
        let fastoracle: Address = env.storage().instance().get(&DataKey::FastOracle).unwrap();
        let details = FastOracleClient::new(&env, &fastoracle)
            .settlement_details(&request_id)
            .ok_or(CondiDexError::FastOracleNotSettled)?;
        let trade_reimbursement = if details.accepted {
            details.execution_capital
        } else {
            0
        };
        let principal_refund = order
            .order_amount
            .checked_sub(trade_reimbursement)
            .ok_or(CondiDexError::InvalidAmount)?;
        let condidex_id = env.current_contract_address();
        let asset: Address = env.storage().instance().get(&DataKey::Asset).unwrap();
        if principal_refund > 0 {
            token::Client::new(&env, &asset).transfer(
                &condidex_id,
                &order.requester,
                &principal_refund,
            );
        }
        if !details.accepted && order.fastoracle_fee_usdc > 0 {
            let fee_asset: Address = env.storage().instance().get(&DataKey::FeeAsset).unwrap();
            token::Client::new(&env, &fee_asset).transfer(
                &condidex_id,
                &order.requester,
                &order.fastoracle_fee_usdc,
            );
        }
        order.finalized = Some(details.accepted);
        env.storage()
            .persistent()
            .set(&DataKey::Order(order_id), &order);
        ConditionalOrderFinalized {
            order_id,
            accepted: details.accepted,
            trade_refund: principal_refund,
            fastoracle_fee_refund_usdc: if details.accepted {
                0
            } else {
                order.fastoracle_fee_usdc
            },
        }
        .publish(&env);
        Ok(())
    }

    pub fn refund_expired_order(env: Env, order_id: u64) -> Result<(), CondiDexError> {
        let order: ConditionalOrder = env
            .storage()
            .persistent()
            .get(&DataKey::Order(order_id))
            .ok_or(CondiDexError::OrderNotFound)?;
        let request_id = order.fastoracle_request_id;
        let fastoracle: Address = env.storage().instance().get(&DataKey::FastOracle).unwrap();
        FastOracleClient::new(&env, &fastoracle)
            .refund_expired(&request_id, &env.current_contract_address());
        Ok(())
    }

    pub fn execute(
        env: Env,
        solver: Address,
        execution_capital: i128,
        payload: Bytes,
    ) -> ExecutionResult {
        let fastoracle: Address = env.storage().instance().get(&DataKey::FastOracle).unwrap();
        require_fastoracle(&fastoracle);
        if execution_capital <= 0 {
            env.panic_with_error(CondiDexError::InvalidAmount);
        }
        solver.require_auth();
        let asset: Address = env.storage().instance().get(&DataKey::Asset).unwrap();
        let recipient: Address = env.storage().instance().get(&DataKey::Recipient).unwrap();
        token::Client::new(&env, &asset).transfer(&solver, &recipient, &execution_capital);
        CondiDexExecution {
            solver,
            recipient: recipient.clone(),
            execution_capital,
            payload,
        }
        .publish(&env);
        ExecutionResult {
            recipient,
            amount_spent: execution_capital,
        }
    }
}
