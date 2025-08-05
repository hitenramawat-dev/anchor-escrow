use anchor_lang::prelude::*;




#[account]
#[derive(InitSpace)]
pub struct Offer{
    pub maker:Pubkey,
    pub mint_a:Pubkey,
    pub mint_a_amount:u64,
    pub mint_b:Pubkey,
    pub mint_b_amount:u64,
    pub bump:u8,
    pub init_offer:i64,
    pub end_offer:i64,
}


#[derive(AnchorSerialize,AnchorDeserialize)]
pub struct OfferData {
   pub mint_a:Pubkey,
   pub mint_b:Pubkey,
   pub mint_a_amount:u64,
   pub mint_b_amount:u64,
   pub end_offer:i64
}

#[derive(AnchorSerialize,AnchorDeserialize)]
pub struct TakeOfferData {
   pub mint_a:Pubkey,
   pub mint_b:Pubkey,
   pub mint_a_amount:u64,
   pub mint_b_amount:u64,
}