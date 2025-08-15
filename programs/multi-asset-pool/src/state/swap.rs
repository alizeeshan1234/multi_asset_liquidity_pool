use anchor_lang::prelude::*;

#[account]
#[derive(Debug, InitSpace)]
pub struct SwapInfo {
    pub user: Pubkey,
    pub associated_pool: Pubkey,
    pub providing_mint: Pubkey,
    pub wanted_mint: Pubkey,
    pub providing_mint_amount: u64,
    pub wanted_mint_amount: u64,
    pub fee_amount: u64,
    pub timestamp: i64,
    pub bump: u8
}