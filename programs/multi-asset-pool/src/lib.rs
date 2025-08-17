pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("BMhjxWXiLaNfThha6Xa2jZtqAU6ru7SM3SLTzn7WfWFj");

#[program]
pub mod multi_asset_pool {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize::handler(ctx)
    }

    pub fn initialize_multi_asset_pool(ctx: Context<InitializeMultiAssetPool>, pool_id: u64) -> Result<()> {
        instructions::initialize_multiasset_pool(ctx, pool_id)
    }

    pub fn initialize_liquidity_provider(ctx: Context<InitLiquidityProvider>) -> Result<()> {
        instructions::init_liquidity_provider(ctx)
    }

    pub fn provide_liquidity(ctx: Context<ProvideLiquidity>, amount: u64, pool_id: u64) -> Result<()> {
        instructions::process_provide_liquidity(ctx, amount, pool_id)
    }

    pub fn initialize_swap(ctx: Context<InitializeSwap>, pool_id: u64, token_a_giving_amount: u64, token_b_wanted_amount: u64) -> Result<()> {
        instructions::process_initialize_swap(ctx, pool_id, token_a_giving_amount, token_b_wanted_amount)
    }

    pub fn swap_tokens(ctx: Context<SwapTokens>, pool_id: u64) -> Result<()> {
        instructions::process_swap_tokens(ctx, pool_id)
    }

    pub fn initialize_pool_price_info(ctx: Context<InitializePoolPriceInfo>, pool_id: u64, pyth_price_feeds: Vec<Pubkey>) -> Result<()> {
        instructions::init_pool_price_info(ctx, pool_id, pyth_price_feeds)
    }

    pub fn fetch_pool_prices(ctx: Context<FetchPoolPrices>, pool_id: u64) -> Result<()> {
        instructions::fetch_pool_prices(ctx, pool_id)
    }
}
