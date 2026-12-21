//! Event emission for `TokenVault` state-mutating operations.
//!
//! Mirrors the dedicated `events` modules in `DripStream`, `DripFactory`,
//! `DripGovernor`, and `TwapOracle`: every state-mutating entry point
//! publishes an event so off-chain indexers and relayers can observe vault
//! activity without diffing storage or watching the underlying token's own
//! transfer events.
//!
//! Publication and the corresponding storage write are part of the same
//! Soroban transaction, so either both commit or both roll back — an event
//! is never emitted for a transition that did not actually persist.

use soroban_sdk::{contracttype, symbol_short, Address, Env, Symbol};

/// Event data payload detailing the fee breakdown for deposits (Issue #687).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DepositEvent {
    pub gross_amount: i128,
    pub fee_amount: i128,
    pub net_amount: i128,
}

/// Emitted by `initialize` when the vault is first set up.
///
/// Topics: `("init", owner)` — the address that owns the vault.
/// Data:   `(token, max_limit)` — the escrowed asset and initial cap.
pub fn initialized(env: &Env, owner: &Address, token: &Address, max_limit: i128) {
    env.events().publish(
        (symbol_short!("init"), owner.clone()),
        (token.clone(), max_limit),
    );
}

/// Emitted by `deposit` after tokens are moved into the vault.
///
/// Topics: `("deposited", from)` — the address that funded the deposit.
/// Data:   `(amount, new_balance)` — the deposited amount and the vault's
/// resulting total balance.
pub fn deposited(env: &Env, from: &Address, amount: i128, new_balance: i128) {
    env.events().publish(
        (symbol_short!("deposited"), from.clone()),
        (amount, new_balance),
    );
}

/// Emitted on deposit to publish a complete fee breakdown for financial accounting (Issue #687).
///
/// Topics: `("TokenDeposited", from)`
/// Data:   `DepositEvent { gross_amount, fee_amount, net_amount }`
pub fn token_deposited(
    env: &Env,
    from: &Address,
    gross_amount: i128,
    fee_amount: i128,
    net_amount: i128,
) {
    let payload = DepositEvent {
        gross_amount,
        fee_amount,
        net_amount,
    };
    env.events()
        .publish((Symbol::new(env, "TokenDeposited"), from.clone()), payload);
}

/// Emitted by `withdraw` after tokens are paid out of the vault.
///
/// Topics: `("withdrawn", caller)` — the owner or delegated operator that
/// authorized the withdrawal.
/// Data:   `(to, amount, new_balance, by_operator)` — the recipient, the
/// withdrawn amount, the vault's resulting total balance, and whether the
/// authorization came from the delegated operator rather than the owner
/// itself (`false` means the owner authorized it). This lets off-chain
/// consumers attribute each payout to the signing role without correlating
/// `caller` against owner-transfer history (issue #662).
pub fn withdrawn(
    env: &Env,
    caller: &Address,
    to: &Address,
    amount: i128,
    new_balance: i128,
    by_operator: bool,
) {
    env.events().publish(
        (symbol_short!("withdrawn"), caller.clone()),
        (to.clone(), amount, new_balance, by_operator),
    );
}

/// Event data payload detailing withdrawal balance reconciliation (Issue #758).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VaultWithdrawal {
    pub token: Address,
    pub recipient: Address,
    pub amount: i128,
    pub previous_balance: i128,
    pub new_balance: i128,
    pub timestamp: u64,
    /// Sum of tracked account reserves for `token` after the release.
    pub new_total_reserved: i128,
}

/// Event data payload for a token-aware vault deposit (Issue #950).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VaultDeposit {
    pub token: Address,
    pub from: Address,
    pub amount: i128,
    pub timestamp: u64,
    /// Sum of tracked account reserves for `token` after the deposit, so
    /// solvency monitors can compare it with the token balance directly.
    pub new_total_reserved: i128,
}

/// Emitted by `deposit_token` after tokens are moved into the vault (Issue #950).
///
/// Topics: `("VaultDeposit", from)`
/// Data:   `VaultDeposit { token, from, amount, timestamp, new_total_reserved }`
pub fn vault_deposit(env: &Env, from: &Address, token: &Address, amount: i128) {
    let payload = VaultDeposit {
        token: token.clone(),
        from: from.clone(),
        amount,
        timestamp: env.ledger().timestamp(),
        new_total_reserved: crate::storage::tracked_liability_for_token(env, token),
    };
    env.events()
        .publish((Symbol::new(env, "VaultDeposit"), from.clone()), payload);
}

/// Emitted on withdrawal to publish balance before and after for off-chain accounting (Issue #758).
///
/// Topics: `("VaultWithdrawal", caller, recipient)`
/// Data:   `VaultWithdrawal { token, recipient, amount, previous_balance, new_balance, timestamp,
/// new_total_reserved }`
pub fn vault_withdrawal(
    env: &Env,
    caller: &Address,
    token: &Address,
    recipient: &Address,
    amount: i128,
    previous_balance: i128,
    new_balance: i128,
) {
    let payload = VaultWithdrawal {
        token: token.clone(),
        recipient: recipient.clone(),
        amount,
        previous_balance,
        new_balance,
        timestamp: env.ledger().timestamp(),
        new_total_reserved: crate::storage::tracked_liability_for_token(env, token),
    };
    env.events().publish(
        (
            Symbol::new(env, "VaultWithdrawal"),
            caller.clone(),
            recipient.clone(),
        ),
        payload,
    );
}

/// Emitted by `set_limit` when the vault's maximum balance cap changes.
///
/// Topics: `("limit_set", caller)` — the owner or delegated operator.
/// Data:   `(old_limit, new_limit)` — the previous and new caps, so
/// indexers can reconstruct the full limit history without a state read.
pub fn limit_set(env: &Env, caller: &Address, old_limit: i128, new_limit: i128) {
    env.events().publish(
        (symbol_short!("limit_set"), caller.clone()),
        (old_limit, new_limit),
    );
}

/// Emitted by `set_operator_withdraw_limit` when the owner configures how much
/// a delegated operator may withdraw in a single call.
pub fn operator_withdraw_limit_set(env: &Env, caller: &Address, old_limit: i128, new_limit: i128) {
    env.events().publish(
        (symbol_short!("op_limit"), caller.clone()),
        (old_limit, new_limit),
    );
}

/// Emitted by `set_operator` when the owner delegates a new operator.
///
/// Topics: `("set_op", caller)` — the owner.
/// Data:   `operator` — the newly delegated operator address.
pub fn operator_set(env: &Env, caller: &Address, operator: &Address) {
    env.events()
        .publish((symbol_short!("set_op"), caller.clone()), operator.clone());
}

/// Emitted by `revoke_operator` when the owner removes the operator.
///
/// Topics: `("rm_op", caller)` — the owner.
/// Data:   none.
pub fn operator_revoked(env: &Env, caller: &Address) {
    env.events()
        .publish((symbol_short!("rm_op"), caller.clone()), ());
}

/// Emitted when the vault transitions from unpaused to paused.
///
/// Topics: `("paused", caller)` — the owner that authorized the halt.
/// Data:   `paused_at` — the ledger timestamp at which the halt took
/// effect, so off-chain infra can positively confirm the transition
/// committed rather than inferring it from a bare `Ok`.
pub fn paused(env: &Env, caller: &Address, paused_at: u64) {
    env.events()
        .publish((symbol_short!("paused"), caller.clone()), paused_at);
}

/// Emitted when the vault transitions from paused back to unpaused.
///
/// Topics: `("unpaused", caller)` — the owner that lifted the halt.
/// Data:   `resumed_at` — the ledger timestamp at which operations resumed.
pub fn unpaused(env: &Env, caller: &Address, resumed_at: u64) {
    env.events()
        .publish((symbol_short!("unpaused"), caller.clone()), resumed_at);
}

/// Emitted by `upgrade` after the vault's own WASM has been replaced.
///
/// Topics: `("upgraded", caller)` — the owner that authorized the swap.
/// Data:   `upgraded_at` — the ledger timestamp at which the swap took effect.
/// Mirrors `DripGovernor`/`TwapOracle`, so indexers can follow the vault's
/// implementation history (issue #651).
pub fn upgraded(env: &Env, caller: &Address, upgraded_at: u64) {
    env.events()
        .publish((symbol_short!("upgraded"), caller.clone()), upgraded_at);
}

/// Emitted by `propose_owner` (step 1 of the 2-step owner transfer).
///
/// Topics: `("propose", caller)` — the current owner.
/// Data:   `new_owner` — the proposed pending owner address.
///
/// The transfer is not complete until `accept_owner` is called by the
/// proposed address. Mirrors `DripGovernor`'s `propose_authority`.
pub fn owner_proposed(env: &Env, caller: &Address, new_owner: &Address) {
    env.events().publish(
        (symbol_short!("propose"), caller.clone()),
        new_owner.clone(),
    );
}

/// Emitted by `accept_owner` (step 2 of the 2-step owner transfer).
///
/// Topics: `("accept", caller)` — the new owner that accepted the transfer.
/// Data:   `old_owner` — the previous owner, who loses ownership.
pub fn owner_accepted(env: &Env, caller: &Address, old_owner: &Address) {
    env.events()
        .publish((symbol_short!("accept"), caller.clone()), old_owner.clone());
}

pub fn owner_proposal_ttl_set(env: &Env, caller: &Address, old_ttl: u64, new_ttl: u64) {
    env.events().publish(
        (symbol_short!("owner_ttl"), caller.clone()),
        (old_ttl, new_ttl),
    );
}

/// Emitted by `initiate_emergency_migration` when a cold storage migration is scheduled (Issue #679).
///
/// Topics: `("em_init", caller)` — the owner.
/// Data:   `(destination, executable_at)`
pub fn emergency_migration_initiated(
    env: &Env,
    caller: &Address,
    destination: &Address,
    executable_at: u64,
) {
    env.events().publish(
        (symbol_short!("em_init"), caller.clone()),
        (destination.clone(), executable_at),
    );
}

/// Emitted by `execute_emergency_migration` when a cold storage migration is executed (Issue #679).
///
/// Topics: `("em_exec", caller)` — the owner.
/// Data:   `(destination, amount)`
pub fn emergency_migration_executed(
    env: &Env,
    caller: &Address,
    destination: &Address,
    amount: i128,
) {
    env.events().publish(
        (symbol_short!("em_exec"), caller.clone()),
        (destination.clone(), amount),
    );
}

/// Emitted by `cancel_emergency_migration` when a pending migration is cancelled (Issue #679).
///
/// Topics: `("em_cancel", caller)` — the owner.
/// Data:   ()
pub fn emergency_migration_cancelled(env: &Env, caller: &Address) {
    env.events()
        .publish((symbol_short!("em_cancel"), caller.clone()), ());
}

pub fn kept_alive(env: &Env, new_ttl: u32) {
    env.events()
        .publish((Symbol::new(env, "kept_alive"),), new_ttl);
}

/// Committed only by the non-reverting deposit reporting endpoint.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VaultDepositFailure {
    pub token: Address,
    pub amount: i128,
    /// 1 = the underlying token transfer rejected the request.
    pub reason_code: u32,
}

pub fn vault_deposit_failed(env: &Env, from: &Address, token: &Address, amount: i128) {
    env.events().publish(
        (Symbol::new(env, "VaultDepositFailed"), from.clone()),
        VaultDepositFailure {
            token: token.clone(),
            amount,
            reason_code: 1,
        },
    );
}

pub fn token_approval_changed(env: &Env, token: &Address, approved: bool) {
    env.events()
        .publish((symbol_short!("tok_allow"), token.clone()), approved);
}

pub fn strategy_approval_changed(env: &Env, strategy: &Address, approved: bool) {
    env.events()
        .publish((symbol_short!("strat_ok"), strategy.clone()), approved);
}

pub fn swept_to_strategy(
    env: &Env,
    caller: &Address,
    token: &Address,
    strategy: &Address,
    amount: i128,
) {
    env.events().publish(
        (symbol_short!("swept"), token.clone(), strategy.clone()),
        (caller.clone(), amount),
    );
}

pub fn vault_keys_refreshed(env: &Env, count: u32) {
    env.events().publish((symbol_short!("keys_ttl"),), count);
}

/// Event data payload for a per-stream reserve deposit (#1074, #1154).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamReserveDeposit {
    pub stream: Address,
    pub token: Address,
    pub from: Address,
    pub amount: i128,
    pub new_stream_reserve: i128,
    pub timestamp: u64,
}

/// Emitted by `reserve_for_stream` after funds are transferred in and reserved (#1154).
///
/// Topics: `("StreamReserveDeposit", stream, token)`
/// Data:   `StreamReserveDeposit { stream, token, from, amount, new_stream_reserve, timestamp }`
pub fn stream_reserve_deposited(
    env: &Env,
    stream: &Address,
    token: &Address,
    from: &Address,
    amount: i128,
    new_stream_reserve: i128,
) {
    let payload = StreamReserveDeposit {
        stream: stream.clone(),
        token: token.clone(),
        from: from.clone(),
        amount,
        new_stream_reserve,
        timestamp: env.ledger().timestamp(),
    };
    env.events().publish(
        (
            Symbol::new(env, "StreamReserveDeposit"),
            stream.clone(),
            token.clone(),
        ),
        payload,
    );
}

/// Event data payload for a per-stream reserve release (#1074, #1154).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamReserveRelease {
    pub stream: Address,
    pub token: Address,
    pub to: Address,
    pub amount: i128,
    pub remaining_stream_reserve: i128,
    pub timestamp: u64,
}

/// Emitted by `stream_withdraw` after reserved funds are released and paid out (#1154).
///
/// Topics: `("StreamReserveRelease", stream, token)`
/// Data:   `StreamReserveRelease { stream, token, to, amount, remaining_stream_reserve, timestamp }`
pub fn stream_reserve_released(
    env: &Env,
    stream: &Address,
    token: &Address,
    to: &Address,
    amount: i128,
    remaining_stream_reserve: i128,
) {
    let payload = StreamReserveRelease {
        stream: stream.clone(),
        token: token.clone(),
        to: to.clone(),
        amount,
        remaining_stream_reserve,
        timestamp: env.ledger().timestamp(),
    };
    env.events().publish(
        (
            Symbol::new(env, "StreamReserveRelease"),
            stream.clone(),
            token.clone(),
        ),
        payload,
    );
}

/// Event data payload for a protocol-fee sweep lifecycle step (#1075, #1154).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProtocolFeeEvent {
    pub token: Address,
    pub counterparty: Address,
    pub amount: i128,
    pub new_fee_balance: i128,
    pub timestamp: u64,
}

/// Emitted by `accrue_protocol_fee` after fee funds are transferred into the vault (#1154).
///
/// Topics: `("ProtocolFeeAccrued", token)`
/// Data:   `ProtocolFeeEvent { token, counterparty: from, amount, new_fee_balance, timestamp }`
pub fn protocol_fee_accrued(
    env: &Env,
    token: &Address,
    from: &Address,
    amount: i128,
    new_fee_balance: i128,
) {
    let payload = ProtocolFeeEvent {
        token: token.clone(),
        counterparty: from.clone(),
        amount,
        new_fee_balance,
        timestamp: env.ledger().timestamp(),
    };
    env.events()
        .publish((Symbol::new(env, "ProtocolFeeAccrued"), token.clone()), payload);
}

/// Emitted by `claim_protocol_fees` after accrued fees are paid out (#1154).
///
/// Topics: `("ProtocolFeeClaimed", token)`
/// Data:   `ProtocolFeeEvent { token, counterparty: to, amount, new_fee_balance: remaining, timestamp }`
pub fn protocol_fee_claimed(
    env: &Env,
    token: &Address,
    to: &Address,
    amount: i128,
    remaining_fee_balance: i128,
) {
    let payload = ProtocolFeeEvent {
        token: token.clone(),
        counterparty: to.clone(),
        amount,
        new_fee_balance: remaining_fee_balance,
        timestamp: env.ledger().timestamp(),
    };
    env.events()
        .publish((Symbol::new(env, "ProtocolFeeClaimed"), token.clone()), payload);
}
