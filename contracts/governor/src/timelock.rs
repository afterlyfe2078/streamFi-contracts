//! Timelock math for proposal execution: the delay between creation and the
//! earliest allowed execution (`eta`), and the grace period after `eta`
//! during which execution is still valid before the proposal expires.
//!
//! `execution_window_secs` (the grace period) was previously accepted from
//! the caller in `propose_actions` with only a non-zero check — an admin
//! could set it to `1` (making on-time execution all but impossible once a
//! transaction landed even a second late) or to `u64::MAX` (making
//! `ProposalExpired` effectively unreachable, defeating the point of a
//! timelock). This module gives it the same min/max validation the delay
//! itself already had via `config::validate_timelock_delay` (#1158).

use crate::errors::Error;

/// Minimum grace period: an executor must have at least this long after
/// `eta` to land the execution transaction.
pub const MIN_GRACE_PERIOD_SECS: u64 = 3_600; // 1 hour

/// Maximum grace period: beyond this, a passed proposal would sit
/// executable for longer than is useful, and signals a misconfigured call.
pub const MAX_GRACE_PERIOD_SECS: u64 = 30 * 24 * 60 * 60; // 30 days

/// Validates that `execution_window_secs` (the grace period) lies within
/// sensible bounds.
pub fn validate_grace_period(execution_window_secs: u64) -> Result<(), Error> {
    if !(MIN_GRACE_PERIOD_SECS..=MAX_GRACE_PERIOD_SECS).contains(&execution_window_secs) {
        return Err(Error::InvalidParam);
    }
    Ok(())
}

/// Earliest timestamp at which a proposal created at `created_at` with
/// timelock delay `delay_secs` may execute.
pub fn compute_eta(created_at: u64, delay_secs: u64) -> Result<u64, Error> {
    created_at.checked_add(delay_secs).ok_or(Error::InvalidParam)
}

/// Latest timestamp at which a proposal with earliest-execution time `eta`
/// and grace period `grace_period_secs` may still execute.
pub fn compute_expiry(eta: u64, grace_period_secs: u64) -> Result<u64, Error> {
    eta.checked_add(grace_period_secs)
        .ok_or(Error::InvalidParam)
}

/// `true` once `now` has passed `eta` — the timelock delay has elapsed.
pub fn timelock_elapsed(now: u64, eta: u64) -> bool {
    now >= eta
}

/// `true` once `now` has passed `expires_at` — the grace period is over and
/// the proposal can no longer be executed.
pub fn has_expired(now: u64, expires_at: u64) -> bool {
    now > expires_at
}

/// `true` while `now` is inside the executable window: on or after `eta`,
/// and on or before `expires_at`.
pub fn is_within_grace_period(now: u64, eta: u64, expires_at: u64) -> bool {
    timelock_elapsed(now, eta) && !has_expired(now, expires_at)
}
