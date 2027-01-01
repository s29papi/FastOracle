use soroban_sdk::{Address, Env};

use crate::{error::Error, events::AssetApprovalUpdated, types::DataKey};

pub fn initialize(env: Env, admin: Address) -> Result<(), Error> {
    if env.storage().instance().has(&DataKey::Admin) {
        return Err(Error::AlreadyInitialized);
    }
    admin.require_auth();
    env.storage().instance().set(&DataKey::Admin, &admin);
    Ok(())
}

pub fn set_asset_allowed(
    env: Env,
    admin: Address,
    asset: Address,
    approved: bool,
) -> Result<(), Error> {
    let stored_admin: Address = env
        .storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(Error::NotAdmin)?;
    if stored_admin != admin {
        return Err(Error::NotAdmin);
    }
    stored_admin.require_auth();
    env.storage()
        .instance()
        .set(&DataKey::AllowedAsset(asset.clone()), &approved);
    AssetApprovalUpdated { asset, approved }.publish(&env);
    Ok(())
}

pub fn is_asset_allowed(env: Env, asset: Address) -> bool {
    env.storage()
        .instance()
        .get(&DataKey::AllowedAsset(asset))
        .unwrap_or(false)
}
