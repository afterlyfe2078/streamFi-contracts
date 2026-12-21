use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::storage::{is_allowlist_enabled, is_token_approved};

/// Enforces the token allowlist on a deposit, when enabled (#1168).
///
/// When the allowlist is disabled (`is_allowlist_enabled` returns `false`),
/// every token passes — the vault runs permissionless. When enabled (the
/// default), `token` must have been explicitly approved via `approve_token`.
pub fn assert_token_allowed(env: &Env, token: &Address) -> Result<(), Error> {
    if !is_allowlist_enabled(env) {
        return Ok(());
    }
    if !is_token_approved(env, token) {
        return Err(Error::TokenNotApprovedForVault);
    }
    Ok(())
}
