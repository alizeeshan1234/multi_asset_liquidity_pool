use anchor_lang::prelude::*;
use anchor_spl::{token::Mint, *};

use crate::state::LiquidityProvider;

#[derive(Accounts)]
pub struct InitLiquidityProvider<'info> {
    #[account(mut)]
    pub provider: Signer<'info>,

    #[account(
        init,
        payer = provider,
        space = 8 + LiquidityProvider::INIT_SPACE,
        seeds = [b"liquidity_provider_account_info", provider.key().as_ref()],
        bump
    )]
    pub liquidity_provider_account_info: Account<'info, LiquidityProvider>,

    pub system_program: Program<'info, System>,
}

pub fn init_liquidity_provider(ctx: Context<InitLiquidityProvider>) -> Result<()> {

    let liquidity_provider_account_info = &mut ctx.accounts.liquidity_provider_account_info;

    liquidity_provider_account_info.provider =  ctx.accounts.provider.key();
    liquidity_provider_account_info.liquidity_pool = Pubkey::default();
    liquidity_provider_account_info.total_liquidity_provided = 0;
    liquidity_provider_account_info.total_liquidity_token_mints = [Pubkey::default(); 10];
    liquidity_provider_account_info.liquidity_provided_per_each_mint = [0; 10];
    liquidity_provider_account_info.latest_liquidity_provided_on = 0;
    liquidity_provider_account_info.liquidity_pool_bump = 0;
    liquidity_provider_account_info.bump = ctx.bumps.liquidity_provider_account_info;
    liquidity_provider_account_info.total_lp_tokens = 0;

    msg!("Liquidity Provider Account Info Initialized: {:?}", liquidity_provider_account_info);

    Ok(())
}