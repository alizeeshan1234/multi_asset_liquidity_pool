use anchor_lang::prelude::*;
use anchor_spl::{token::{Mint, Token, TokenAccount}, *};

use crate::MultiAssetPool;

#[derive(Accounts)]
#[instruction(pool_id: u64)]
pub struct InitializeMultiAssetPool<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    pub mint_a: Account<'info, Mint>,

    pub mint_b: Account<'info, Mint>,

    pub mint_c: Account<'info, Mint>,

    pub mint_d: Account<'info, Mint>,

    #[account(
        init_if_needed,
        payer = admin,
        space = 8 + MultiAssetPool::INIT_SPACE,
        seeds = [b"multi_asset_pool", admin.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub multi_asset_pool_account: Account<'info, MultiAssetPool>,

     #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"lp_mint", admin.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump,
        mint::authority = multi_asset_pool_account,
        mint::decimals = 6
    )]
    pub lp_mint: Account<'info, Mint>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"token_vault", mint_a.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump,
        token::mint = mint_a,
        token::authority = multi_asset_pool_account,
    )]
    pub token_vault_a: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"token_vault", mint_b.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump,
        token::mint = mint_b,
        token::authority = multi_asset_pool_account,
    )]
    pub token_vault_b: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"token_vault", mint_c.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump,
        token::mint = mint_c,
        token::authority = multi_asset_pool_account,
    )]
    pub token_vault_c: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [b"token_vault", mint_d.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump,
        token::mint = mint_d,
        token::authority = multi_asset_pool_account,
    )]
    pub token_vault_d: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,

    pub token_program: Program<'info, Token>,
}

pub fn initialize_multiasset_pool(ctx: Context<InitializeMultiAssetPool>, pool_id: u64) -> Result<()> {

    let multi_asset_pool_account = &mut ctx.accounts.multi_asset_pool_account;
    multi_asset_pool_account.pool_id = pool_id;
    multi_asset_pool_account.authority = ctx.accounts.admin.key();
    multi_asset_pool_account.lp_mint = ctx.accounts.lp_mint.key();

    multi_asset_pool_account.token_mints = Vec::new();
    multi_asset_pool_account.token_mints.push(ctx.accounts.mint_a.key());
    multi_asset_pool_account.token_mints.push(ctx.accounts.mint_b.key());
    multi_asset_pool_account.token_mints.push(ctx.accounts.mint_c.key());
    multi_asset_pool_account.token_mints.push(ctx.accounts.mint_d.key());

    multi_asset_pool_account.token_vaults = Vec::new();
    multi_asset_pool_account.token_vaults.push(ctx.accounts.token_vault_a.key());
    multi_asset_pool_account.token_vaults.push(ctx.accounts.token_vault_b.key());
    multi_asset_pool_account.token_vaults.push(ctx.accounts.token_vault_c.key());
    multi_asset_pool_account.token_vaults.push(ctx.accounts.token_vault_d.key());

    multi_asset_pool_account.bump = ctx.bumps.multi_asset_pool_account;

    multi_asset_pool_account.weights = vec![25, 25, 25, 25];

    multi_asset_pool_account.token_vault_bumps = Vec::new();
    multi_asset_pool_account.token_vault_bumps.push(ctx.bumps.token_vault_a);
    multi_asset_pool_account.token_vault_bumps.push(ctx.bumps.token_vault_b);
    multi_asset_pool_account.token_vault_bumps.push(ctx.bumps.token_vault_c);
    multi_asset_pool_account.token_vault_bumps.push(ctx.bumps.token_vault_d);

    msg!("Multi-Asset Pool Initialized Successfully!");
    msg!("Multi-Asset Pool Info: {:?}", multi_asset_pool_account);

    Ok(())
}