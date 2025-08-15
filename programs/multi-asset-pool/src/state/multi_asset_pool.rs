use anchor_lang::prelude::*;

#[account]
#[derive(Debug, InitSpace)]
pub struct MultiAssetPool {
    pub pool_id: u64,
    pub authority: Pubkey,
    pub lp_mint: Pubkey,
    #[max_len(10)]
    pub token_mints: Vec<Pubkey>,
    #[max_len(10)]
    pub token_vaults: Vec<Pubkey>,
    pub bump: u8,
    #[max_len(10)]
    pub weights: Vec<u16>,
    #[max_len(10)]
    pub token_vault_bumps: Vec<u8>,
}