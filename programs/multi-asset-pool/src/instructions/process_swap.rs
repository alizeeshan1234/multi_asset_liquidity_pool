use anchor_lang::prelude::*;
use anchor_spl::{associated_token::*, token::{mint_to, transfer_checked, Mint, MintTo, Token, TokenAccount, TransferChecked}};

use crate::state::*;

#[derive(Accounts)]
#[instruction(pool_id: u64)]
pub struct SwapTokens<'info> {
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
        mut,
        seeds = [b"swap_account_info", user.key().as_ref()],
        bump
    )]
    pub swap_info_account: Account<'info, SwapInfo>,

    #[account(
        mut,
        seeds = [b"swap_fees_vault", multi_asset_pool_account.key().as_ref()],
        bump,
        token::mint = providing_mint,
        token::authority = multi_asset_pool_account
    )]
    pub swap_fees_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"token_vault", providing_mint.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub token_vault_a: Account<'info, TokenAccount>,

     #[account(
        mut,
        seeds = [b"token_vault", wanted_mint.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub token_vault_b: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = providing_mint,
        associated_token::authority = user,
    )]
    pub provider_providing_mint_ata: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = wanted_mint,
        associated_token::authority = user,
    )]
    pub provider_wanted_mint_ata: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,

    pub token_program: Program<'info, Token>,

    pub associated_token_program: Program<'info, AssociatedToken>
}

pub fn process_swap_tokens(ctx: Context<SwapTokens>, pool_id: u64) -> Result<()> {
    let multi_asset_pool = &ctx.accounts.multi_asset_pool_account;
    let swap_info = &ctx.accounts.swap_info_account;

    require!(
        swap_info.user == ctx.accounts.user.key(),
        SwapError::InvalidSwapUser
    );
    require!(
        swap_info.providing_mint == ctx.accounts.providing_mint.key(),
        SwapError::InvalidProvidingMint
    );
    require!(
        swap_info.wanted_mint == ctx.accounts.wanted_mint.key(),
        SwapError::InvalidWantedMint
    );

    let amount_in = swap_info.providing_mint_amount;
    let expected_amount_out = swap_info.wanted_mint_amount;
    let fee_amount = swap_info.fee_amount;

    require!(amount_in > 0, SwapError::InvalidAmount);
    require!(expected_amount_out > 0, SwapError::InvalidAmount);
    
    let vault_a_balance = ctx.accounts.token_vault_a.amount;
    let vault_b_balance = ctx.accounts.token_vault_b.amount;
    
    require!(vault_a_balance > 0 && vault_b_balance > 0, SwapError::InsufficientLiquidity);

    let amount_in_after_fee = amount_in.checked_sub(fee_amount).unwrap();

    let numerator = vault_b_balance
        .checked_mul(amount_in_after_fee)
        .ok_or(SwapError::MathOverflow)?;
    
    let denominator = vault_a_balance
        .checked_add(amount_in_after_fee)
        .ok_or(SwapError::MathOverflow)?;
    
    let actual_amount_out = numerator
        .checked_div(denominator)
        .ok_or(SwapError::MathOverflow)?;

    let tolerance = expected_amount_out.checked_div(100).unwrap_or(0);
    require!(
        actual_amount_out >= expected_amount_out.saturating_sub(tolerance),
        SwapError::SlippageExceeded
    );
    
    require!(actual_amount_out <= vault_b_balance, SwapError::InsufficientLiquidity);

    let transfer_to_vault_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        TransferChecked {
            from: ctx.accounts.provider_providing_mint_ata.to_account_info(),
            mint: ctx.accounts.providing_mint.to_account_info(),
            to: ctx.accounts.token_vault_a.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        },
    );

    transfer_checked(
        transfer_to_vault_ctx,
        amount_in,
        ctx.accounts.providing_mint.decimals,
    )?;

    let admin_key = ctx.accounts.admin.key();
    let pool_id_bytes = pool_id.to_le_bytes();
    let seeds = &[
        b"multi_asset_pool",
        admin_key.as_ref(),
        pool_id_bytes.as_ref(),
        &[multi_asset_pool.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    let transfer_fee_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        TransferChecked {
            from: ctx.accounts.token_vault_a.to_account_info(),
            mint: ctx.accounts.providing_mint.to_account_info(),
            to: ctx.accounts.swap_fees_vault.to_account_info(),
            authority: multi_asset_pool.to_account_info(),
        },
        signer_seeds,
    );

    transfer_checked(
        transfer_fee_ctx,
        fee_amount,
        ctx.accounts.providing_mint.decimals,
    )?;

    let transfer_to_user_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        TransferChecked {
            from: ctx.accounts.token_vault_b.to_account_info(),
            mint: ctx.accounts.wanted_mint.to_account_info(),
            to: ctx.accounts.provider_wanted_mint_ata.to_account_info(),
            authority: multi_asset_pool.to_account_info(),
        },
        signer_seeds,
    );

    transfer_checked(
        transfer_to_user_ctx,
        actual_amount_out,
        ctx.accounts.wanted_mint.decimals,
    )?;

    msg!("Swap executed: {} -> {}, fee: {}", amount_in, actual_amount_out, fee_amount);

    Ok(())
}

#[error_code]
pub enum SwapError {
    #[msg("Invalid swap amount")]
    InvalidAmount,
    #[msg("Insufficient liquidity in pool")]
    InsufficientLiquidity,
    #[msg("Slippage tolerance exceeded")]
    SlippageExceeded,
    #[msg("Math operation overflow")]
    MathOverflow,
    #[msg("Invalid swap user - user doesn't match initialized swap")]
    InvalidSwapUser,
    #[msg("Invalid providing mint - doesn't match initialized swap")]
    InvalidProvidingMint,
    #[msg("Invalid wanted mint - doesn't match initialized swap")]
    InvalidWantedMint,
}