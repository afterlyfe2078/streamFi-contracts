use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotAuthorized = 1,
    InvalidParam = 2,
    AlreadyInitialized = 3,
    /// Refused to revoke the last `Admin`, which would freeze governance.
    LastAdmin = 4,
    /// The governor has not been initialised yet (required storage keys
    /// are missing).
    NotInitialized = 5,
    /// The governor is under an emergency pause; parameter changes are halted.
    ContractPaused = 6,
    /// `pause` was called while the governor was already paused.
    AlreadyPaused = 7,
    /// `unpause` was called while the governor was not paused.
    NotPaused = 8,
    /// A cross-contract call into `DripFactory` (`pause_factory`/
    /// `unpause_factory`) failed or was rejected by the factory.
    FactoryCallFailed = 9,
    /// No pending authority transfer to accept.
    NoPendingAuthority = 10,
    /// Caller is not the pending authority.
    NotPendingAuthority = 11,
    /// The WASM hash provided to `upgrade` is all zeros (invalid).
    InvalidWasmHash = 12,
    /// Proposal not found.
    ProposalNotFound = 13,
    /// Proposal has expired (execution window elapsed).
    ProposalExpired = 14,
    /// Proposal has already been executed or cancelled.
    ProposalNotPending = 15,
    /// Minimum timelock delay has not elapsed since proposal creation.
    TimelockNotMet = 16,
    /// Quorum threshold not met for proposal execution.
    QuorumNotMet = 17,
    /// Voter has already cast a vote on this proposal.
    AlreadyVoted = 18,
    /// Voter had zero checkpointed voting weight at the proposal's snapshot ledger.
    InsufficientVotingWeight = 19,
    /// An admin authority transfer is already pending.
    AdminTransferAlreadyInProgress = 20,
    /// Proposal stake configuration is missing or invalid.
    ProposalStakeNotConfigured = 21,
    /// Quorum not reached - insufficient turnout (distinct from ProposalDefeated).
    QuorumNotReached = 22,
    /// Timelock delay has not yet elapsed for proposal execution.
    TimelockNotElapsed = 23,
    /// The author already has the maximum number of open proposals (#1169).
    TooManyActiveProposals = 24,
    /// Voting has not opened for this proposal yet (#1157).
    VotingNotStarted = 25,
    /// The proposal's snapshot ledger is zero or lies in the future (#1157).
    InvalidSnapshotLedger = 26,
    /// Governance proposal timelock has not yet matured before execution (#972).
    ProposalTimelockNotMatured = 27,
}
