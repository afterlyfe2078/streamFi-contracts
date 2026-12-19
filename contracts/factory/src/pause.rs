use soroban_sdk::Env;
use soroban_sdk::symbol_short;

use crate::storage::DataKey;

/// Error when a pause reason is invalid (e.g. out of range).
#[derive(Clone, Debug)]
pub struct InvalidPauseReason;

/// A pause reason code and its associated timestamp.
///
/// Reason codes are defined by the protocol; 0 means "unspecified / generic".
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PausedReason {
    pub reason_code: u32,
    pub timestamp: u64,
}

/// Reads the emergency-pause flag and its associated reason.
///
/// Defaults to `false` (unpaused) when the key has never been set — e.g. a
/// factory that was initialized before this feature existed. This keeps the
/// flag backward-compatible: an absent entry means "running normally".
/// When the flag is `true`, the reason is always present.
pub fn is_paused(env: &Env) -> (bool, Option<PausedReason>) {
    let paused: bool = env
        .storage()
        .instance()
        .get(&DataKey::Paused)
        .unwrap_or(false);
    if !paused {
        return (false, None);
    }
    let reason: PausedReason = env
        .storage()
        .instance()
        .get(&DataKey::PausedReason)
        .unwrap_or(PausedReason {
            reason_code: 0,
            timestamp: 0,
        });
    (true, Some(reason))
}

/// Writes the emergency-pause flag and reason directly to instance storage.
///
/// # Module Boundary & Access Control
/// This is a low-level internal storage helper. It does **not** perform caller
/// authorization (such as checking governor gating via `require_auth`) or
/// enforce state invariants (such as checking if the factory is already paused
/// or unpaused).
///
/// Callers (e.g., [`DripFactory::pause`] and [`DripFactory::unpause`] in `lib.rs`)
/// are responsible for verifying caller authorization, checking current pause
/// state transitions, updating TTL, and emitting public events.
pub fn set_paused(env: &Env, paused: bool, reason_code: u32) {
    env.storage().instance().set(&DataKey::Paused, &paused);
    if paused {
        env.storage()
            .instance()
            .set(&DataKey::PausedReason, &PausedReason {
                reason_code,
                timestamp: env.ledger().timestamp(),
            });
    } else {
        // When unpausing, clear the reason entry.
        env.storage().instance().remove(&DataKey::PausedReason);
    }
}
