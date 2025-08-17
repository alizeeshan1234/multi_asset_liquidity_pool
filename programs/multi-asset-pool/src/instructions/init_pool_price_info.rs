use anchor_lang::prelude::*;

use crate::state::*;

use crate::error::ErrorCode;

#[derive(Accounts)]
#[instruction(pool_id: u64, pyth_price_feeds: Vec<Pubkey>)]
pub struct InitializePoolPriceInfo<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        seeds = [b"multi_asset_pool", admin.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub multi_asset_pool_account: Account<'info, MultiAssetPool>,

    #[account(
        init,
        payer = admin,
        space = 8 + PoolPriceInfo::INIT_SPACE,
        seeds = [b"pool_price_info", multi_asset_pool_account.key().as_ref()],
        bump
    )]
    pub pool_price_info: Account<'info, PoolPriceInfo>,

    pub system_program: Program<'info, System>,
}

pub fn init_pool_price_info(
    ctx: Context<InitializePoolPriceInfo>, 
    _pool_id: u64,
    pyth_price_feeds: Vec<Pubkey>
) -> Result<()> {

    let pool_price_info = &mut ctx.accounts.pool_price_info;
    let multi_asset_pool = &ctx.accounts.multi_asset_pool_account;

    require!(pyth_price_feeds.len() == multi_asset_pool.token_mints.len(), ErrorCode::InvalidPriceFeed);

    require!(
        pyth_price_feeds.len() <= crate::MAX_TOKENS,
        ErrorCode::ExceedsMaxTokens
    );

    pool_price_info.pool = multi_asset_pool.key();
    pool_price_info.authority = ctx.accounts.admin.key();
    pool_price_info.pyth_price_feeds = pyth_price_feeds;
    pool_price_info.token_mints = multi_asset_pool.token_mints.clone();
    pool_price_info.current_prices_usd = vec![0; multi_asset_pool.token_mints.len()];
    pool_price_info.vault_balances = vec![0; multi_asset_pool.token_mints.len()];
    pool_price_info.token_values_usd = vec![0; multi_asset_pool.token_mints.len()];
    pool_price_info.total_pool_value_usd = 0;
    pool_price_info.total_lp_supply = 0;
    pool_price_info.price_per_lp_token = 0;
    pool_price_info.last_update_timestamp = 0;
    pool_price_info.bump = ctx.bumps.pool_price_info;

    msg!("Pool Price Info initialized for pool: {}", multi_asset_pool.key());
    msg!("Pyth price feeds: {:?}", pool_price_info.pyth_price_feeds);

    Ok(())
}