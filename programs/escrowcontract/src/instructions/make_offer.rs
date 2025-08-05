use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, token_interface::{Mint, TokenAccount, TokenInterface,TransferChecked,transfer_checked}};

use crate::{MyErrors, Offer, OfferData};



#[derive(Accounts)]
pub struct MakeOffer<'info>{

    #[account(mut)]
    pub maker:Signer<'info>,

    #[account(mut)]
    pub mint_a:InterfaceAccount<'info,Mint>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = maker,
        associated_token::token_program = token_program,
    )]
    pub mint_a_ata:InterfaceAccount<'info,TokenAccount>,


    #[account(mut)]
    pub mint_b:InterfaceAccount<'info,Mint>,

    #[account(
        init,
        payer = maker,
        seeds = [b"escrow-info",maker.key().as_ref(),mint_a.key().as_ref()],
        bump,
        space = 8 + Offer::INIT_SPACE,
    )]
    pub escrow_pda:Account<'info,Offer>,


    #[account(
        init,
        payer = maker,
        associated_token::mint = mint_a,
        associated_token::authority = escrow_pda,
        associated_token::token_program = token_program,
        
    )]
    pub escrow_ata:InterfaceAccount<'info,TokenAccount>,



    pub system_program:Program<'info,System>,
    pub token_program:Interface<'info,TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,

}


impl MakeOffer<'_> {

    pub fn make_offer(&mut self,data:OfferData,bumps:MakeOfferBumps) -> Result<()> {

        let current_time = Clock::get()?.unix_timestamp;
        
        require!(data.mint_a_amount > 0, MyErrors::ZeroAmount);
        require!(data.mint_b_amount > 0, MyErrors::ZeroAmount);
        require!(data.end_offer > current_time, MyErrors::InvalidDuration);

        // make offer pda baby
        self.escrow_pda.set_inner(Offer { 
            maker: self.maker.key(), 
            mint_a: data.mint_a, 
            mint_a_amount: data.mint_a_amount, 
            mint_b: data.mint_b, 
            mint_b_amount: data.mint_b_amount, 
            bump: bumps.escrow_pda, 
            init_offer: Clock::get()?.unix_timestamp, 
            end_offer:data.end_offer, 
        });


        // transfer token_a to escrow account

        let ctx = CpiContext::new(
            self.token_program.to_account_info(), 
            TransferChecked {
                from:self.mint_a_ata.to_account_info(),
                to:self.escrow_ata.to_account_info(),
                mint:self.mint_a.to_account_info(),
                authority:self.maker.to_account_info(),
            }
        );

        transfer_checked(ctx,data.mint_a_amount,self.mint_a.decimals)?;


        msg!("Token-A transfer from user-ata to escrow-ata");


        Ok(())
    }
    
}



