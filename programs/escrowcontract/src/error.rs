use anchor_lang::prelude::*;






#[error_code]
pub enum MyErrors {

    #[msg("time expired")]
    TimeExpired,
    #[msg("token address doesn't match a ")]
    TokenAMatch,
    #[msg("token address doesn't match b")]
    TokenBMatch,
    #[msg("token amount doesn't match a")]
    TokenAmountA,
    #[msg("token amount doesn't match b")]
    TokenAmountB,
    #[msg("time duration incorrect")]
    InvalidDuration,
    #[msg("token amount can't be 0")]
    ZeroAmount,
    #[msg("not valid owenr")]
    IllegalOwner,
}