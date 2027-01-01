//! Redemption Queue Program for RWA Token Redemption
//!
//! This program manages a FIFO queue for token redemption requests,
//! with compliance validation and time-based processing.
//!
//! # Features
//! - FIFO queue processing
//! - Daily processing limits
//! - Compliance validation per request
//! - Emergency pause capability
//! - Partial redemption support

#![allow(clippy::arithmetic_side_effects)]

pub mod contexts;
pub mod errors;
pub mod events;
pub mod states;

use anchor_lang::prelude::*;

declare_id!("7ZXHDy9UPt26k6bk712Tksdeed98njiURaEbupnzkgXJ");

pub const MAX_QUEUE_SIZE: usize = 10000;
pub const DEFAULT_DAILY_LIMIT: u64 = 1000000000; // 1000 tokens
pub const MIN_REDEMPTION_AMOUNT: u64 = 1;
pub const MAX_REDEMPTION_AMOUNT: u64 = 1000000;

#[program]
pub mod redemption_queue {
    use super::*;

    pub fn submit_redemption(
        ctx: Context<SubmitRedemption>,
        token_amount: u64,
        destination: Pubkey,
    ) -> Result<()> {
        let queue = &mut ctx.accounts.queue;
        let request = &mut ctx.accounts.request;

        require!(token_amount >= MIN_REDEMPTION_AMOUNT, ErrorCode::MinimumAmount);
        require!(token_amount <= MAX_REDEMPTION_AMOUNT, ErrorCode::MaximumAmount);
        require!(!queue.paused, ErrorCode::QueuePaused);

        let current_time = Clock::get()?.unix_timestamp;
        let requests_today = queue.requests_today;
        let daily_limit = queue.daily_limit;

        require!(
            requests_today < daily_limit,
            ErrorCode::DailyLimitReached
        );

        request.request_id = queue.next_request_id;
        request.token_amount = token_amount;
        request.destination = destination;
        request.submitter = ctx.accounts.user_authority.key();
        request.status = RequestStatus::Pending;
        request.submitted_at = current_time;
        request.processed_at = None;
        request.processing_timestamp = None;

        queue.next_request_id += 1;
        queue.requests_today += 1;
        queue.pending_count += 1;
        queue.total_processed += 1;

        request.key = ctx.accounts.request.key();

        emit!(RedemptionSubmitted {
            request_id: request.request_id,
            submitter: request.submitter,
            token_amount,
            destination,
            timestamp: current_time,
        });

        msg!("✅ Redemption submitted: {} tokens", token_amount);

        Ok(())
    }

    pub fn process_redemption(
        ctx: Context<ProcessRedemption>,
        request_id: u64,
    ) -> Result<()> {
        let queue = &mut ctx.accounts.queue;
        let request = &mut ctx.accounts.request;

        require!(request.status == RequestStatus::Pending, ErrorCode::AlreadyProcessed);
        require!(!queue.paused, ErrorCode::QueuePaused);
        require!(request.request_id == request_id, ErrorCode::InvalidRequestId);

        request.status = RequestStatus::Processing;
        request.processing_timestamp = Some(Clock::get()?.unix_timestamp);

        emit!(RedemptionProcessing {
            request_id,
            submitter: request.submitter,
            timestamp: request.processing_timestamp.unwrap(),
        });

        msg!("✅ Redemption processing: {} tokens", request.token_amount);

        Ok(())
    }

    pub fn complete_redemption(
        ctx: Context<CompleteRedemption>,
        request_id: u64,
    ) -> Result<()> {
        let queue = &mut ctx.accounts.queue;
        let request = &mut ctx.accounts.request;

        require!(request.request_id == request_id, ErrorCode::InvalidRequestId);
        require!(request.status == RequestStatus::Processing, ErrorCode::NotProcessing);

        request.status = RequestStatus::Completed;
        request.processed_at = Some(Clock::get()?.unix_timestamp);

        queue.pending_count -= 1;
        queue.total_processed += 1;

        emit!(RedemptionCompleted {
            request_id,
            submitter: request.submitter,
            token_amount: request.token_amount,
            timestamp: request.processed_at.unwrap(),
        });

        msg!("✅ Redemption completed: {} tokens", request.token_amount);

        Ok(())
    }

    pub fn cancel_redemption(
        ctx: Context<CancelRedemption>,
        request_id: u64,
    ) -> Result<()> {
        let request = &mut ctx.accounts.request;

        require!(request.request_id == request_id, ErrorCode::InvalidRequestId);
        require!(request.status == RequestStatus::Pending, ErrorCode::NotPending);
        require!(request.submitter == ctx.accounts.user_authority.key(), ErrorCode::Unauthorized);

        request.status = RequestStatus::Cancelled;

        emit!(RedemptionCancelled {
            request_id,
            submitter: request.submitter,
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Redemption cancelled: {} tokens", request.token_amount);

        Ok(())
    }

    pub fn toggle_queue_pause(ctx: Context<ToggleQueuePause>, paused: bool) -> Result<()> {
        let queue = &mut ctx.accounts.queue;

        require!(
            queue.authority == ctx.accounts.authority.key(),
            ErrorCode::Unauthorized
        );

        queue.paused = paused;

        emit!(QueueToggled {
            paused,
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Queue {} by authority {}", 
             if paused { "paused" } else { "unpaused" });

        Ok(())
    }

    pub fn initialize_queue(ctx: Context<InitializeQueue>) -> Result<()> {
        let queue = &mut ctx.accounts.queue;

        queue.authority = ctx.accounts.authority.key();
        queue.daily_limit = DEFAULT_DAILY_LIMIT;
        queue.pending_count = 0;
        queue.next_request_id = 0;
        queue.requests_today = 0;
        queue.total_processed = 0;
        queue.paused = false;
        queue.bump = ctx.bumps.queue;

        emit!(QueueInitialized {
            authority: queue.authority,
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("✅ Redemption queue initialized");

        Ok(())
    }
}
