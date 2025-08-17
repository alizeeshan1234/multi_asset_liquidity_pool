use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, TokenAccount};
use pyth_sdk_solana::{load_price_feed_from_account_info};

use crate::state::*;
use crate::error::ErrorCode;

#[derive(Accounts)]
#[instruction(pool_id: u64)]
pub struct FetchPoolPrices<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub authority: AccountInfo<'info>,

    #[account(
        seeds = [b"multi_asset_pool", authority.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub multi_asset_pool_account: Account<'info, MultiAssetPool>,

    #[account(
        mut,
        seeds = [b"pool_price_info", multi_asset_pool_account.key().as_ref()],
        bump
    )]
    pub pool_price_info: Account<'info, PoolPriceInfo>,

    #[account(
        seeds = [b"lp_mint", authority.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump,
        mint::authority = multi_asset_pool_account,
        mint::decimals = 6
    )]
    pub lp_mint: Account<'info, Mint>,

    pub pyth_price_feed_a: AccountInfo<'info>,

    pub pyth_price_feed_b: AccountInfo<'info>,

    pub pyth_price_feed_c: AccountInfo<'info>,

    pub pyth_price_feed_d: AccountInfo<'info>,

    #[account(
        seeds = [b"token_vault", multi_asset_pool_account.token_mints[0].as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub token_vault_a: Account<'info, TokenAccount>,

    #[account(
        seeds = [b"token_vault", multi_asset_pool_account.token_mints[1].as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub token_vault_b: Account<'info, TokenAccount>,

    #[account(
        seeds = [b"token_vault", multi_asset_pool_account.token_mints[2].as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub token_vault_c: Account<'info, TokenAccount>,

    #[account(
        seeds = [b"token_vault", multi_asset_pool_account.token_mints[3].as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub token_vault_d: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
}

pub fn fetch_pool_prices(
    ctx: Context<FetchPoolPrices>,
    pool_id: u64
) -> Result<()> {

    let pool_price_info = &mut ctx.accounts.pool_price_info;
    let multi_asset_pool = &ctx.accounts.multi_asset_pool_account;
    let clock = Clock::get()?;
    let max_age = 300;

    pool_price_info.current_prices_usd.clear();
    pool_price_info.vault_balances.clear();
    pool_price_info.token_values_usd.clear();
    pool_price_info.total_pool_value_usd = 0;

    let mut total_value_usd: u64 = 0;

    let price_feeds = [
        &ctx.accounts.pyth_price_feed_a,
        &ctx.accounts.pyth_price_feed_b,
        &ctx.accounts.pyth_price_feed_c,
        &ctx.accounts.pyth_price_feed_d,
    ];

    let token_vaults = [
        &ctx.accounts.token_vault_a,
        &ctx.accounts.token_vault_b,
        &ctx.accounts.token_vault_c,
        &ctx.accounts.token_vault_d,
    ];

    let num_tokens = multi_asset_pool.token_mints.len();
    require!(num_tokens <= 4, ErrorCode::ExceedsMaxTokens);

    for i in 0..num_tokens {
        let price_feed_account = price_feeds[i];
        let vault_account = token_vaults[i];

        require!(
            price_feed_account.key() == pool_price_info.pyth_price_feeds[i],
            ErrorCode::InvalidVaultIndex,
        );

        let price_feed = load_price_feed_from_account_info(price_feed_account)
            .map_err(|_| ErrorCode::InvalidPriceFeed)?;

        let current_price = price_feed.get_price_no_older_than(clock.unix_timestamp, max_age).unwrap();

        require!(current_price.price > 0, ErrorCode::InvalidPriceData);

        let price_age = clock.unix_timestamp - current_price.publish_time;
        require!(price_age <= 60, ErrorCode::PriceTooOld);

        let price_usd = normalize_price_to_usd_alt(current_price.price, current_price.expo)?;

        let vault_balance = vault_account.amount;

        let token_value_usd = calculate_token_value_usd_alt(vault_balance, price_usd)?;

        pool_price_info.current_prices_usd.push(price_usd);
        pool_price_info.vault_balances.push(vault_balance);
        pool_price_info.token_values_usd.push(token_value_usd);

        total_value_usd = total_value_usd
            .checked_add(token_value_usd)
            .ok_or(ErrorCode::MathOverflow)?;

        msg!(
            "Token {}: Price = ${}, Balance = {}, Value = ${}", 
            i, 
            price_usd as f64 / 1_000_000.0, 
            vault_balance, 
            token_value_usd as f64 / 1_000_000.0
        );
    }

     if pool_price_info.total_lp_supply > 0 {
        pool_price_info.price_per_lp_token = total_value_usd
            .checked_mul(1_000_000) // Scale to 6 decimals
            .ok_or(ErrorCode::MathOverflow)?
            .checked_div(pool_price_info.total_lp_supply)
            .ok_or(ErrorCode::DivisionByZero)?;
    } else {
        pool_price_info.price_per_lp_token = 0;
    }

    msg!("Pool price info updated successfully!");
    msg!("Total pool value: ${}", total_value_usd as f64 / 1_000_000.0);
    msg!("LP token price: ${}", pool_price_info.price_per_lp_token as f64 / 1_000_000.0);

    Ok(())
}

pub fn normalize_price_to_usd_alt(price: i64, expo: i32) -> Result<u64> {
    let abs_price = price.abs() as u64;
    
    if expo >= 0 {
        Ok(abs_price
            .checked_mul(10_u64.pow(expo as u32))
            .ok_or(ErrorCode::MathOverflow)?)
    } else {
        let divisor = 10_u64.pow((-expo) as u32);
        Ok(abs_price
            .checked_div(divisor)
            .ok_or(ErrorCode::DivisionByZero)?)
    }
}

pub fn calculate_token_value_usd_alt(balance: u64, price_usd: u64) -> Result<u64> {
    Ok(balance
        .checked_mul(price_usd)
        .ok_or(error!(ErrorCode::MathOverflow))?
        .checked_div(1_000_000)
        .ok_or(error!(ErrorCode::DivisionByZero))?)
}
