use anchor_lang::prelude::*;

pub mod error;
pub use error::*;

pub mod state;
pub use state::*;

pub mod instructions;
pub use instructions::*;



declare_id!("6cKtYps5uorxefVzrMuPfBYMvBh2J2a5JazWBTAdL8sz");

#[program]
pub mod escrowcontract {
    use super::*;

    
    pub fn make_offer(ctx:Context<MakeOffer>,data:OfferData) -> Result<()> {
        let bumps = ctx.bumps;
        ctx.accounts.make_offer(data, bumps)
    }

    pub fn take_offer(ctx:Context<TakeOffer>,data:TakeOfferData) -> Result<()> {
        let bumps = ctx.bumps;
        ctx.accounts.taker_offer(bumps, data)
    }
    

}
