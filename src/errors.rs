use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Database error: {0}")]
    Database(String),
    
    #[error("Network error: {0}")]
    Network(String),
    
    #[error("Consensus error: {0}")]
    Consensus(String),
    
    #[error("Token error: {0}")]
    Token(TokenError),
    
    #[error("Bridge error: {0}")]
    Bridge(BridgeError),
    
    #[error("Governance error: {0}")]
    Governance(GovernanceError),
    
    #[error("Staking error: {0}")]
    Staking(StakingError),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("API error: {0}")]
    Api(String),
    
    #[error("Crypto error: {0}")]
    Crypto(String),
    
    #[error("Serialization error: {0}")]
    Serialization(String),
    
    #[error("Invalid address: {0}")]
    InvalidAddress(String),
    
    #[error("Insufficient balance: required {required}, available {available}")]
    InsufficientBalance { required: u64, available: u64 },
    
    #[error("Invalid amount: {0}")]
    InvalidAmount(u64),
    
    #[error("Unauthorized operation")]
    Unauthorized,
    
    #[error("Operation not found")]
    NotFound,
    
    #[error("Operation already exists")]
    AlreadyExists,
    
    #[error("Operation timeout")]
    Timeout,
    
    #[error("Internal error: {0}")]
    Internal(String),
}

#[derive(Error, Debug)]
pub enum TokenError {
    #[error("Token is paused")]
    TokenPaused,
    
    #[error("Insufficient allowance")]
    InsufficientAllowance,
    
    #[error("Invalid recipient")]
    InvalidRecipient,
    
    #[error("Transfer amount exceeds limit")]
    TransferAmountExceedsLimit,
    
    #[error("Minting not allowed")]
    MintingNotAllowed,
    
    #[error("Burning not allowed")]
    BurningNotAllowed,
}

#[derive(Error, Debug)]
pub enum BridgeError {
    #[error("Transfer not found")]
    TransferNotFound,
    
    #[error("Transfer already processed")]
    TransferAlreadyProcessed,
    
    #[error("Insufficient signatures")]
    InsufficientSignatures,
    
    #[error("Invalid signature")]
    InvalidSignature,
    
    #[error("Transfer not expired")]
    TransferNotExpired,
    
    #[error("Unsupported source chain")]
    UnsupportedSourceChain,
    
    #[error("Unsupported target chain")]
    UnsupportedTargetChain,
    
    #[error("Validator inactive")]
    ValidatorInactive,
    
    #[error("Insufficient stake")]
    InsufficientStake,
}

#[derive(Error, Debug)]
pub enum GovernanceError {
    #[error("Proposal not found")]
    ProposalNotFound,
    
    #[error("Proposal already executed")]
    ProposalAlreadyExecuted,
    
    #[error("Voting not active")]
    VotingNotActive,
    
    #[error("Already voted")]
    AlreadyVoted,
    
    #[error("No voting power")]
    NoVotingPower,
    
    #[error("Insufficient voting power")]
    InsufficientVotingPower,
    
    #[error("Quorum not met")]
    QuorumNotMet,
    
    #[error("Proposal rejected")]
    ProposalRejected,
    
    #[error("Voting still active")]
    VotingStillActive,
}

#[derive(Error, Debug)]
pub enum StakingError {
    #[error("No staking position")]
    NoStakingPosition,
    
    #[error("Position not active")]
    PositionNotActive,
    
    #[error("Lock period not ended")]
    LockPeriodNotEnded,
    
    #[error("Insufficient stake amount")]
    InsufficientStakeAmount,
    
    #[error("Invalid lock period")]
    InvalidLockPeriod,
    
    #[error("No rewards to claim")]
    NoRewardsToClaim,
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Internal(err.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Error::Serialization(err.to_string())
    }
}

impl From<bincode::Error> for Error {
    fn from(err: bincode::Error) -> Self {
        Error::Serialization(err.to_string())
    }
}

impl From<rocksdb::Error> for Error {
    fn from(err: rocksdb::Error) -> Self {
        Error::Database(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>; 