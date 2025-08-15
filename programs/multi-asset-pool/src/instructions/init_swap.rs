use anchor_lang::prelude::*;
use anchor_spl::{token::{Mint, Token, TokenAccount}, *};

use crate::{MultiAssetPool, SwapInfo};

#[derive(Accounts)]
#[instruction(pool_id: u64, token_a_giving_amount: u64, token_b_wanted_amount: u64)]
pub struct InitializeSwap<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub admin: AccountInfo<'info>,

    pub providing_mint: Account<'info, Mint>,

    pub wanted_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"multi_asset_pool", admin.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub multi_asset_pool_account: Account<'info, MultiAssetPool>,

    #[account(
        init_if_needed,
        payer = user,
        space = 8 + SwapInfo::INIT_SPACE,
        seeds = [b"swap_account_info", user.key().as_ref()],
        bump
    )]
    pub swap_info_account: Account<'info, SwapInfo>,

    #[account(
        init,
        payer = user,
        seeds = [b"swap_fees_vault", multi_asset_pool_account.key().as_ref()],
        bump,
        token::mint = providing_mint,
        token::authority = multi_asset_pool_account
    )]
    pub swap_fees_vault: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,

    pub token_program: Program<'info, Token>,
}

pub fn process_initialize_swap(ctx: Context<InitializeSwap>, _pool_id: u64, token_a_giving_amount: u64, token_b_wanted_amount: u64) -> Result<()> {

    let swap_info_account = &mut ctx.accounts.swap_info_account;
    let multi_asset_pool_account = &ctx.accounts.multi_asset_pool_account;

    swap_info_account.user = ctx.accounts.user.key();
    swap_info_account.associated_pool = multi_asset_pool_account.key();
    swap_info_account.providing_mint = ctx.accounts.providing_mint.key();
    swap_info_account.wanted_mint = ctx.accounts.wanted_mint.key();
    swap_info_account.providing_mint_amount = token_a_giving_amount;
    swap_info_account.wanted_mint_amount = token_b_wanted_amount;

    let fee_rate_bps: u64 = 30; 
    let fee_amount = std::cmp::max(
    token_a_giving_amount
        .checked_mul(fee_rate_bps)
        .unwrap()
        .checked_div(10_000)
        .unwrap(),
        1 
    );

    swap_info_account.fee_amount = fee_amount;
    swap_info_account.timestamp = Clock::get()?.unix_timestamp;
    swap_info_account.bump = ctx.bumps.swap_info_account;

    msg!("Swap Initialized Successfully with info: {:?}", swap_info_account);

    Ok(())
}
