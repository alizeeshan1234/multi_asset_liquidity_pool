use anchor_lang::prelude::*;

pub const MAX_TOKENS: usize = 10;

#[account]
#[derive(Debug, InitSpace)]
pub struct PoolPriceInfo {
    pub pool: Pubkey,

    pub authority: Pubkey,

    #[max_len(10)]
    pub pyth_price_feeds: Vec<Pubkey>,

    #[max_len(10)]
    pub token_mints: Vec<Pubkey>,

    #[max_len(10)]
    pub current_prices_usd: Vec<u64>,

    #[max_len(10)]
    pub vault_balances: Vec<u64>,

    #[max_len(10)]
    pub token_values_usd: Vec<u64>,

    pub total_pool_value_usd: u64,

    pub total_lp_supply: u64,

    pub price_per_lp_token: u64,

    pub last_update_timestamp: i64,

    pub bump: u8,
}

