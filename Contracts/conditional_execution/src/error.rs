use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    RequestNotFound = 2,
    RequestExpired = 3,
    AlreadyFilled = 4,
    WrongSolver = 5,
    NotReadyToSettle = 6,
    InvalidOutcome = 7,
    EscrowTooSmall = 8,
    WrongRequester = 9,
    AlreadyInitialized = 10,
    NotAdmin = 11,
    UnsupportedAsset = 12,
    InsufficientBacking = 13,
}
