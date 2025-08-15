use anchor_lang::prelude::*;
use anchor_spl::{associated_token::*, token::{mint_to, transfer_checked, Mint, MintTo, Token, TokenAccount, TransferChecked}};

use crate::state::*;
use crate::error::ErrorCode;

#[derive(Accounts)]
#[instruction(amount: u64, pool_id: u64)]
pub struct ProvideLiquidity<'info> {
    #[account(mut)]
    pub liquidity_provider: Signer<'info>,

    pub authority: AccountInfo<'info>,

    pub providing_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"multi_asset_pool", authority.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub multi_asset_pool_account: Account<'info, MultiAssetPool>,

    #[account(
        mut,
        seeds = [b"lp_mint", authority.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub lp_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"token_vault", providing_mint.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub token_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"liquidity_provider_account_info", liquidity_provider.key().as_ref()],
        bump
    )]
    pub liquidity_provider_account_info: Account<'info, LiquidityProvider>,

    #[account(
        init_if_needed,
        payer = liquidity_provider,
        associated_token::mint = providing_mint,
        associated_token::authority = liquidity_provider
    )]
    pub provider_ata: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = liquidity_provider,
        associated_token::mint = lp_mint,
        associated_token::authority = liquidity_provider,
    )]
    pub provider_lp_mint_ata: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,

    pub token_program: Program<'info, Token>,

    pub associated_token_program: Program<'info, AssociatedToken>
}

pub fn process_provide_liquidity(ctx: Context<ProvideLiquidity>, amount: u64, pool_id: u64) -> Result<()> {

    let multi_asset_pool = &mut ctx.accounts.multi_asset_pool_account;
    let liquidity_provider_info = &mut ctx.accounts.liquidity_provider_account_info;
    let clock = Clock::get()?;

    let mint_index = multi_asset_pool.token_mints
        .iter()
        .position(|&mint| mint == ctx.accounts.providing_mint.key())
        .ok_or(ErrorCode::UnsupportedMint)?;

    let vault_bump = multi_asset_pool
        .token_vault_bumps
        .get(mint_index)
        .ok_or(ErrorCode::InvalidVaultIndex)?;

    require!(mint_index < 10, ErrorCode::ExceedsMaxTokens);

    let pool_weight = multi_asset_pool.weights.get(mint_index).unwrap_or(&25);

    let transfer_accounts = TransferChecked {
        from: ctx.accounts.provider_ata.to_account_info(),
        to: ctx.accounts.token_vault.to_account_info(),
        mint: ctx.accounts.providing_mint.to_account_info(),
        authority: ctx.accounts.liquidity_provider.to_account_info()
    };

    let transfer_cpi_context = CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_accounts);

    transfer_checked(transfer_cpi_context, amount, ctx.accounts.providing_mint.decimals)?;

    let pool_id = multi_asset_pool.pool_id.to_le_bytes();
    let pool_seeds = &[
        b"multi_asset_pool",
        multi_asset_pool.authority.as_ref(),
        pool_id.as_ref(),
        &[ctx.bumps.multi_asset_pool_account],
    ];
    let signer_seeds = &[&pool_seeds[..]];

    let mint_account = MintTo {
        mint: ctx.accounts.lp_mint.to_account_info(),
        to: ctx.accounts.provider_lp_mint_ata.to_account_info(),
        authority: multi_asset_pool.to_account_info(),
    };

    let mint_context = CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), mint_account, signer_seeds);

    let lp_tokens_to_mint = calculate_lp_tokens(
        amount,
        *pool_weight,
        ctx.accounts.lp_mint.supply,
        ctx.accounts.token_vault.amount
    )?;

    mint_to(mint_context, lp_tokens_to_mint)?;

    if liquidity_provider_info.liquidity_pool == Pubkey::default() {
        liquidity_provider_info.liquidity_pool = ctx.accounts.multi_asset_pool_account.key();
    };

    if liquidity_provider_info.total_liquidity_token_mints[mint_index] == Pubkey::default() {
        liquidity_provider_info.total_liquidity_token_mints[mint_index] = ctx.accounts.providing_mint.key();
    };

    liquidity_provider_info.liquidity_provided_per_each_mint[mint_index] = liquidity_provider_info
        .liquidity_provided_per_each_mint[mint_index]
        .checked_add(amount)
        .ok_or(ErrorCode::MathOverflow)?;

    liquidity_provider_info.total_liquidity_provided = liquidity_provider_info.total_liquidity_provided.checked_add(amount).unwrap();

    liquidity_provider_info.latest_liquidity_provided_on = clock.unix_timestamp;

    liquidity_provider_info.total_lp_tokens = liquidity_provider_info.total_lp_tokens.checked_add(lp_tokens_to_mint).unwrap();

    msg!("Liquidity Provider Account Info: {:?}", liquidity_provider_info);
    msg!("Liquidity Pool Info: {:?}", ctx.accounts.multi_asset_pool_account.clone());

    Ok(())
}

fn calculate_lp_tokens(
    deposit_amount: u64,
    token_weight: u16,
    current_lp_supply: u64,
    current_vault_balance: u64,
) -> Result<u64> {
    //First liquidity provider
    if current_lp_supply == 0 {
        Ok(deposit_amount)
    } else {

        if current_vault_balance == 0 {
            return Ok(deposit_amount);
        }

        let proportion = (deposit_amount as u128)
            .checked_mul(current_lp_supply as u128)
            .ok_or(ErrorCode::MathOverflow)?
            .checked_div(current_vault_balance as u128)
            .ok_or(ErrorCode::DivisionByZero)?;

        let weighted_proportion = proportion
            .checked_mul(token_weight as u128)
            .ok_or(ErrorCode::MathOverflow)?
            .checked_div(100)
            .ok_or(ErrorCode::DivisionByZero)?;

        Ok(weighted_proportion as u64)
    }
}