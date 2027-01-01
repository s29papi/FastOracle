use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Bytes, Env,
};

use crate::{require_fastoracle, ExecutionResult};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum CondiDexError {
    AlreadyInitialized = 1,
    InvalidAmount = 2,
}

#[contract]
pub struct CondiDex;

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
    Recipient,
}

#[contractimpl]
impl CondiDex {
    /// Configure the simple demo action: transfer the selected token from each solver to recipient.
    pub fn initialize(
        env: Env,
        admin: Address,
        fastoracle: Address,
        asset: Address,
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
        env.storage()
            .instance()
            .set(&DataKey::Recipient, &recipient);
        Ok(())
    }

    /// Target interface called by FastOracle during a solver fill.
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
