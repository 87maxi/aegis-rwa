//! Redemption Queue - Contexts

use anchor_lang::prelude::*;
use anchor_spl::token_2022::{Token2022, TokenAccount};

#[derive(Accounts)]
pub struct SubmitRedemption<'info> {
    #[account(mut, seeds = [b"queue"], bump)]
    pub queue: Account<'info, Queue>,
    
    #[account(
        init,
        payer = payer,
        seeds = [b"request", request_id.as_bytes()],
        bump,
        space = 8 + std::mem::size_of::<RedemptionRequest>(),
    )]
    pub request: Account<'info, RedemptionRequest>,
    
    #[account(mut)]
    pub payer: Signer<'info>,
    
    pub user_authority: Signer<'info>,
    
    #[account(constraint = request_id == queue.next_request_id)]
    pub request_id: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ProcessRedemption<'info> {
    #[account(mut)]
    pub queue: Account<'info, Queue>,
    
    #[account(mut, seeds = [b"request", request_id.to_string().as_bytes()], bump)]
    pub request: Account<'info, RedemptionRequest>,
    
    pub user_authority: Signer<'info>,
    
    pub request_id: u64,
}

#[derive(Accounts)]
pub struct CompleteRedemption<'info> {
    #[account(mut)]
    pub queue: Account<'info, Queue>,
    
    #[account(mut, seeds = [b"request", request_id.to_string().as_bytes()], bump)]
    pub request: Account<'info, RedemptionRequest>,
    
    pub user_authority: Signer<'info>,
    
    pub request_id: u64,
}

#[derive(Accounts)]
pub struct CancelRedemption<'info> {
    #[account(mut)]
    pub queue: Account<'info, Queue>,
    
    #[account(mut, seeds = [b"request", request_id.to_string().as_bytes()], bump)]
    pub request: Account<'info, RedemptionRequest>,
    
    pub user_authority: Signer<'info>,
    
    pub request_id: u64,
}

#[derive(Accounts)]
pub struct ToggleQueuePause<'info> {
    #[account(mut, seeds = [b"queue"], bump)]
    pub queue: Account<'info, Queue>,
    
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct InitializeQueue<'info> {
    #[account(
        init,
        payer = payer,
        seeds = [b"queue"],
        bump,
        space = 8 + std::mem::size_of::<Queue>(),
    )]
    pub queue: Account<'info, Queue>,
    
    #[account(mut)]
    pub payer: Signer<'info>,
    
    pub authority: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}
