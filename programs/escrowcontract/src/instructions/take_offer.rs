use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken, 
    token_interface::{Mint, TokenAccount, TokenInterface,TransferChecked,transfer_checked}};

use crate::{MyErrors, Offer, TakeOfferData};





#[derive(Accounts)]
pub struct TakeOffer<'info> {

    #[account(mut)]
    pub taker:Signer<'info>,


    #[account(mut)]
    pub maker:SystemAccount<'info>,

    #[account(mut)]
    pub mint_a:InterfaceAccount<'info,Mint>,

    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = mint_b,
        associated_token::authority = maker,
        associated_token::token_program = token_program,

    )]

    pub mint_b_ata_maker:InterfaceAccount<'info,TokenAccount>,

    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = mint_a,
        associated_token::authority = taker,
        associated_token::token_program = token_program,

    )]

    pub mint_a_ata_taker:InterfaceAccount<'info,TokenAccount>,

    #[account(mut)]
    pub mint_b:InterfaceAccount<'info,Mint>,


    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = taker,
        associated_token::token_program = token_program,

    )]
    pub mint_b_ata:InterfaceAccount<'info,TokenAccount>,

    #[account(
        seeds = [b"escrow-info",escrow_pda.maker.as_ref(),mint_a.key().as_ref()],
        bump = escrow_pda.bump,
    )]
    pub escrow_pda:Account<'info,Offer>,


    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = escrow_pda,
        associated_token::token_program = token_program,
    )]
    pub escrow_ata:InterfaceAccount<'info,TokenAccount>,


    pub system_program:Program<'info,System>,
    pub token_program:Interface<'info,TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,

}


//mint_b,mint_b_amount,mint_a_amount,mint_a,

impl TakeOffer<'_> {

    pub fn taker_offer(&mut self,bumps:TakeOfferBumps,data:TakeOfferData) -> Result<()> {

        let current_time = Clock::get()?.unix_timestamp;

        require!( current_time  < self.escrow_pda.end_offer,MyErrors::TimeExpired);
        require!(self.escrow_pda.mint_a == data.mint_a,MyErrors::TokenAMatch);
        require!(self.escrow_pda.mint_b == data.mint_b,MyErrors::TokenBMatch);
        require!(self.escrow_pda.mint_a_amount == data.mint_a_amount,MyErrors::TokenAmountA);
        require!(self.escrow_pda.mint_b_amount == data.mint_b_amount,MyErrors::TokenAmountB);


        let ctx_maker = CpiContext::new(
            self.token_program.to_account_info(),
            TransferChecked{
                from:self.mint_b_ata.to_account_info(),
                to:self.mint_b_ata_maker.to_account_info(),
                mint:self.mint_b.to_account_info(),
                authority:self.taker.to_account_info(),
            }
        );


        transfer_checked(ctx_maker,self.escrow_pda.mint_b_amount, self.mint_b.decimals)?;

        msg!("Transfer from taker --> maker ");

        let maker = self.escrow_pda.maker;
        let mint_address = &self.mint_a.key();

        //b"escrow-info",escrow_pda.maker.as_ref(),mint_a.key().as_ref()
        let seeds:&[&[u8]] = &[
            b"escrow-info",
            maker.as_ref(),
            mint_address.as_ref(),
            &[self.escrow_pda.bump]
        ];

        let signer_seeds = &[seeds];

        let ctx_taker = CpiContext::new_with_signer(
            self.token_program.to_account_info(), 
            TransferChecked{
                from:self.escrow_ata.to_account_info(),
                to:self.mint_a_ata_taker.to_account_info(),
                mint:self.mint_a.to_account_info(),
                authority:self.escrow_pda.to_account_info()
            }, 
            signer_seeds,
        );

        transfer_checked(ctx_taker,self.escrow_pda.mint_a_amount, self.mint_a.decimals)?;

        msg!("Transfer from escrow_ata --> taker ");

        Ok(())
    }
    
}


