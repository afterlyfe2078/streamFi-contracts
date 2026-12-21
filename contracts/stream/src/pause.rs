//! Maximum pause duration enforcement and the permissionless auto-resume
//! safety valve for `DripStream`.
//!
//! A paused stream's `paused_at` timestamp is frozen while every other
//! clock (`start_time`, `end_time`, rate checkpoints) is only shifted once
//! `resume()` runs. Left paused long enough, the underlying ledger entries
//! risk falling out of the TTL window before anything else touches them and
//! the host turns that into an opaque "entry archived" error — `resume()`
//! already refuses to run past `ttl::MAX_PAUSE_SECS` for exactly this
//! reason (see `Error::PauseThresholdNotMet`).
//!
//! What was missing: that refusal only ever fires inside `resume()`, which
//! only the sender or a delegated operator can call. If they go quiet, the
//! stream has no way back short of `force_cancel`, whose own threshold is
//! caller-supplied at creation with no upper bound tying it to
//! `MAX_PAUSE_SECS` — so there can be a window where `resume()` is already
//! refusing to run but `force_cancel` isn't allowed yet either. `auto_resume`
//! is a permissionless safety valve any keeper can call to resume a stream
//! that is still inside the safe window, before it ever reaches that trap;
//! it never moves funds, so nothing is lost by letting anyone trigger it.

use crate::errors::Error;

/// Re-exported from `ttl` so callers only need `pause::MAX_PAUSE_SECS`.
pub use crate::ttl::MAX_PAUSE_SECS;

/// Returns the elapsed pause duration, failing if resuming now would cross
/// the maximum safe pause duration cap.
pub fn checked_pause_duration(now: u64, paused_at: u64) -> Result<u64, Error> {
    let paused_duration = now.checked_sub(paused_at).ok_or(Error::ArithmeticOverflow)?;
    if paused_duration > MAX_PAUSE_SECS {
        return Err(Error::PauseThresholdNotMet);
    }
    Ok(paused_duration)
}

/// `true` while a stream paused at `paused_at` is still safely resumable
/// (manually or via `auto_resume`) as of `now`.
pub fn is_safe_to_resume(now: u64, paused_at: u64) -> bool {
    now.checked_sub(paused_at)
        .map(|paused_duration| paused_duration <= MAX_PAUSE_SECS)
        .unwrap_or(false)
}
