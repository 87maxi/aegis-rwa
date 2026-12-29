//! RWA AMM - Account Contexts

use anchor_lang::prelude::*;
use anchor_spl::token_2022::{Token2022, Mint, TokenAccount};

/// Initialize pool context
#[derive(Accounts)]
pub struct InitializePool<'info> {
    /// Pool account
    #[account(
        init,
        payer = payer,
        seeds = [b"pool", token_a_mint.key().as_ref(), token_b_mint.key().as_ref()],
        bump,
        space = 8 + std::mem::size_of::<Pool>(),
    )]
    pub pool: Account<'info, Pool>,

    /// Token A mint
    pub token_a_mint: Account<'info, Mint>,

    /// Token B mint
    pub token_b_mint: Account<'info, Mint>,

    /// Token A vault (PDA)
    #[account(
        init,
        payer = payer,
        seeds = [b"vault", pool.key().as_ref(), token_a_mint.key().as_ref()],
        bump,
        token_program = token_program,
    )]
    pub token_a_vault: Account<'info, TokenAccount>,

    /// Token B vault (PDA)
    #[account(
        init,
        payer = payer,
        seeds = [b"vault", pool.key().as_ref(), token_b_mint.key().as_ref()],
        bump,
        token_program = token_program,
    )]
    pub token_b_vault: Account<'info, TokenAccount>,

    /// Pool signer (PDA for vault operations)
    #[account(
        seeds = [b"pool_signer", pool.key().as_ref()],
        bump,
    )]
    pub pool_signer: SystemAccount<'info>,

    /// Pool LP mint
    #[account(
        init,
        payer = payer,
        seeds = [b"lp_mint", pool.key().as_ref()],
        bump,
        mint::authority = pool_signer.key(),
        mint::freeze_authority = Some(pool_signer.key()),
        token_program = token_program,
    )]
    pub pool_lp_mint: Account<'info, Mint>,

    /// LP token vault for user
    #[account(
        init,
        payer = payer,
        associated_token::mint = pool_lp_mint,
        associated_token::authority = user_authority,
        token_program = token_program,
    )]
    pub user_lp_token: Account<'info, TokenAccount>,

    /// Authority (can pause/unpause)
    pub authority: Signer<'info>,

    /// Payer
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Token program
    pub token_program: Program<'info, Token2022>,

    /// System program
    pub system_program: Program<'info, System>,
}

/// Swap context
#[derive(Accounts)]
pub struct Swap<'info> {
    /// Pool account
    #[account(mut)]
    pub pool: Account<'info, Pool>,

    /// User source token
    #[account(mut)]
    pub user_source: Account<'info, TokenAccount>,

    /// User destination token
    #[account(mut)]
    pub user_destination: Account<'info, TokenAccount>,

    /// Pool token A vault
    #[account(mut)]
    pub pool_token_a: Account<'info, TokenAccount>,

    /// Pool token B vault
    #[account(mut)]
    pub pool_token_b: Account<'info, TokenAccount>,

    /// Pool signer
    #[account(
        seeds = [b"pool_signer", pool.key().as_ref()],
        bump,
    )]
    pub pool_signer: SystemAccount<'info>,

    /// User authority
    pub user_authority: Signer<'info>,

    /// Token program
    pub token_program: Program<'info, Token2022>,
}

/// Add liquidity context
#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    /// Pool account
    #[account(mut)]
    pub pool: Account<'info, Pool>,

    /// User token A
    #[account(mut)]
    pub user_token_a: Account<'info, TokenAccount>,

    /// User token B
    #[account(mut)]
    pub user_token_b: Account<'info, TokenAccount>,

    /// User LP token
    #[account(mut)]
    pub user_lp_token: Account<'info, TokenAccount>,

    /// Pool token A vault
    #[account(mut)]
    pub pool_token_a: Account<'info, TokenAccount>,

    /// Pool token B vault
    #[account(mut)]
    pub pool_token_b: Account<'info, TokenAccount>,

    /// User authority
    pub user_authority: Signer<'info>,

    /// Token program
    pub token_program: Program<'info, Token2022>,
}

/// Remove liquidity context
#[derive(Accounts)]
pub struct RemoveLiquidity<'info> {
    /// Pool account
    #[account(mut)]
    pub pool: Account<'info, Pool>,

    /// User token A
    #[account(mut)]
    pub user_token_a: Account<'info, TokenAccount>,

    /// User token B
    #[account(mut)]
    pub user_token_b: Account<'info, TokenAccount>,

    /// User LP token
    #[account(mut)]
    pub user_lp_token: Account<'info, TokenAccount>,

    /// Pool token A vault
    #[account(mut)]
    pub pool_token_a: Account<'info, TokenAccount>,

    /// Pool token B vault
    #[account(mut)]
    pub pool_token_b: Account<'info, TokenAccount>,

    /// Pool signer
    #[account(
        seeds = [b"pool_signer", pool.key().as_ref()],
        bump,
    )]
    pub pool_signer: SystemAccount<'info>,

    /// User authority
    pub user_authority: Signer<'info>,

    /// Token program
    pub token_program: Program<'info, Token2022>,
}

/// Claim fees context
#[derive(Accounts)]
pub struct ClaimFees<'info> {
    /// Pool account
    #[account(mut)]
    pub pool: Account<'info, Pool>,

    /// User token A
    #[account(mut)]
    pub user_token_a: Account<'info, TokenAccount>,

    /// User token B
    #[account(mut)]
    pub user_token_b: Account<'info, TokenAccount>',

    /// User LP token
    pub user_lp_token: Account<'info, TokenAccount>,

    /// Pool token A vault
    #[account(mut)]
    pub pool_token_a: Account<'info, TokenAccount>,

    /// Pool token B vault
    #[account(mut)]
    pub pool_token_b: Account<'info, TokenAccount>,

    /// User authority
    pub user_authority: Signer<'info>,

    /// Token program
    pub token_program: Program<'info, Token2022>,
}

/// Manage pool pause context
#[derive(Accounts)]
pub struct ManagePoolPause<'info> {
    /// Pool account
    #[account(mut)]
    pub pool: Account<'info, Pool>,

    /// Authority
    pub authority: Signer<'info>,
}
