use anchor_lang::prelude::*;

#[account]
#[derive(Debug, InitSpace)]
pub struct LiquidityProvider {
    pub provider: Pubkey,                  // The LP's wallet
    pub liquidity_pool: Pubkey,            // The pool they belong to
    pub total_liquidity_provided: u64,      // Overall liquidity across all mints
    pub total_liquidity_token_mints: [Pubkey; 10],  // Fixed array instead of Vec
    pub liquidity_provided_per_each_mint: [u64; 10],// Fixed array instead of Vec
    pub latest_liquidity_provided_on: i64,  // Timestamp
    pub total_lp_tokens: u64,
    pub liquidity_pool_bump: u8,            // Optional: pool PDA bump
    pub bump: u8,                           // LP account PDA bump
}

