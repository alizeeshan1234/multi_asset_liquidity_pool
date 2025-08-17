use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Custom error message")]
    CustomError,

    UnsupportedMint,

    InvalidVaultIndex,

    ExceedsMaxTokens,

    DivisionByZero,

    MathOverflow,

    InsufficientLpTokens,

    InsufficientVaultBalance,

    MathUnderflow,

    NoLiquidityInPool,

    EmptyVault,

    InvalidAuthority,

    InvalidPriceFeed,

    InvalidPriceData,

    PriceTooOld,
}
