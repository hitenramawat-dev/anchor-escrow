use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface,TransferChecked,transfer_checked};

use crate::{MyErrors, Offer};


#[derive(Accounts)]
pub struct CloseOffer<'info>{

    #[account(mut)]
    pub maker: Signer<'info>,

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
        mut,
        seeds = [b"escrow-info",escrow_pda.maker.as_ref(),mint_a.key().as_ref()],
        bump,
        constraint = escrow_pda.maker == maker.key() @ MyErrors::IllegalOwner,
        close = maker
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

}


impl CloseOffer<'_> {
    
    pub fn close_offer(&mut self) -> Result<()> {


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

        let ctx = CpiContext::new_with_signer(
            self.token_program.to_account_info(), 
            TransferChecked{
                from:self.escrow_ata.to_account_info(),
                to:self.mint_a_ata.to_account_info(),
                mint:self.mint_a.to_account_info(),
                authority:self.escrow_pda.to_account_info()
            }, 
            signer_seeds
        );

        transfer_checked(ctx, self.escrow_pda.mint_a_amount, self.mint_a.decimals)?;


        msg!("Offer cancelled and tokens returned");

        Ok(())
    }
}