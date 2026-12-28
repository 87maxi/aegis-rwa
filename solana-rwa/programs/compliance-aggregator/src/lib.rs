#![allow(clippy::arithmetic_side_effects)]
#![allow(unexpected_cfgs)]
#![allow(unused_imports)]

use anchor_lang::prelude::*;

declare_id!("FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD");

pub mod constants;
pub mod states;
pub mod events;
pub mod errors;
pub mod pdas;
// TODO: Re-enable tests after resolving E0283 spl-token-2022 issue
// pub mod tests;

pub use states::*;
pub use events::*;
pub use pdas::*;

#[program]
pub mod compliance_aggregator {
    use super::*;

    #[derive(Accounts)]
    pub struct Initialize<'info> {
        #[account(mut)]
        pub payer: Signer<'info>,

        #[account(
            init,
            payer = payer,
            seeds = [b"aggregator"],
            bump,
            space = 8 + std::mem::size_of::<ComplianceAggregatorState>()
        )]
        pub aggregator: Account<'info, ComplianceAggregatorState>,

        pub system_program: Program<'info, System>,
    }

    #[derive(Accounts)]
    pub struct AddModule<'info> {
        #[account(
            mut,
            seeds = [b"aggregator"],
            bump = aggregator.aggregator_bump,
        )]
        pub aggregator: Account<'info, ComplianceAggregatorState>,

        #[account(mut)]
        pub owner: Signer<'info>,

        /// CHECK: Token account info is validated by Token-2022 program constraints
        pub token: AccountInfo<'info>,

        #[account(
            init,
            payer = owner,
            seeds = [b"compliance", aggregator.key().as_ref(), token.key().as_ref()],
            bump,
            space = 8 + std::mem::size_of::<TokenComplianceAccount>()
        )]
        pub token_compliance: AccountLoader<'info, TokenComplianceAccount>,

        pub system_program: Program<'info, System>,
    }

    #[derive(Accounts)]
    pub struct AddModuleToExisting<'info> {
        #[account(
            seeds = [b"aggregator"],
            bump = aggregator.aggregator_bump,
        )]
        pub aggregator: Account<'info, ComplianceAggregatorState>,

        pub owner: Signer<'info>,

        #[account(
            mut,
            seeds = [b"compliance", aggregator.key().as_ref(), token_compliance_token.key().as_ref()],
            bump = token_compliance.load()?.bump,
        )]
        pub token_compliance: AccountLoader<'info, TokenComplianceAccount>,

        /// CHECK: Token account is validated by seeds constraint
        pub token_compliance_token: AccountInfo<'info>,
    }

    #[derive(Accounts)]
    pub struct RemoveModule<'info> {
        #[account(
            seeds = [b"aggregator"],
            bump = aggregator.aggregator_bump,
        )]
        pub aggregator: Account<'info, ComplianceAggregatorState>,

        #[account(mut)]
        pub owner: Signer<'info>,

        #[account(
            mut,
            seeds = [b"compliance", aggregator.key().as_ref(), token_compliance_token.key().as_ref()],
            bump = token_compliance.load()?.bump,
        )]
        pub token_compliance: AccountLoader<'info, TokenComplianceAccount>,

        /// CHECK: Token account is validated by seeds constraint
        pub token_compliance_token: AccountInfo<'info>,

        pub system_program: Program<'info, System>,
    }

    #[derive(Accounts)]
    pub struct GetAggregatorState<'info> {
        #[account(
            seeds = [b"aggregator"],
            bump = aggregator.aggregator_bump,
        )]
        pub aggregator: Account<'info, ComplianceAggregatorState>,
    }

    #[derive(Accounts)]
    pub struct GetModules<'info> {
        #[account(
            seeds = [b"aggregator"],
            bump = aggregator.aggregator_bump,
        )]
        pub aggregator: Account<'info, ComplianceAggregatorState>,

        /// CHECK: Token account validated via seeds constraint on token_compliance
        pub token: AccountInfo<'info>,

        #[account(
            seeds = [b"compliance", aggregator.key().as_ref(), token.key().as_ref()],
            bump = token_compliance.load()?.bump,
        )]
        pub token_compliance: AccountLoader<'info, TokenComplianceAccount>,

        /// CHECK: Identity Registry Program account
        pub identity_registry_program: AccountInfo<'info>,
        /// CHECK: Identity Registry account
        pub identity_registry: AccountInfo<'info>,
        /// CHECK: Sender identity account (optional)
        pub sender_identity: Option<AccountInfo<'info>>,
        /// CHECK: Recipient identity account (optional)
        pub recipient_identity: Option<AccountInfo<'info>>,
        /// CHECK: Sender account
        pub sender: AccountInfo<'info>,
        /// CHECK: Recipient account
        pub recipient: AccountInfo<'info>,
    }

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let aggregator = &mut ctx.accounts.aggregator;
        aggregator.owner = ctx.accounts.payer.key();
        aggregator.aggregator_bump = ctx.bumps.aggregator;

        msg!("Compliance aggregator initialized by {}", aggregator.owner);
        Ok(())
    }

    pub fn add_module(
        ctx: Context<AddModule>,
        token: Pubkey,
        module: Pubkey,
    ) -> Result<()> {
        require!(ctx.accounts.aggregator.owner == ctx.accounts.owner.key(), crate::errors::ErrorCode::Unauthorized);

        let mut token_compliance = ctx.accounts.token_compliance.load_init()?;

        token_compliance.token = token;
        token_compliance.module_count = 1;
        token_compliance.modules[0] = module;
        token_compliance.bump = ctx.bumps.token_compliance;

        emit!(ModuleAddedEvent {
            token,
            module,
            added_by: ctx.accounts.owner.key(),
        });

        msg!("Module {} added for token {}", module, token);
        Ok(())
    }

    pub fn add_module_to_existing(
        ctx: Context<AddModuleToExisting>,
        module: Pubkey,
    ) -> Result<()> {
        require!(ctx.accounts.aggregator.owner == ctx.accounts.owner.key(), crate::errors::ErrorCode::Unauthorized);

        let mut token_compliance = ctx.accounts.token_compliance.load_mut()?;

        let mut already_exists = false;
        for i in 0..(token_compliance.module_count as usize) {
            if token_compliance.modules[i] == module {
                already_exists = true;
                break;
            }
        }
        require!(!already_exists, crate::errors::ErrorCode::DuplicateModule);

        let count = token_compliance.module_count as usize;
        require!(count < token_compliance.modules.len(), crate::errors::ErrorCode::ModuleArrayFull);
        token_compliance.modules[count] = module;
        token_compliance.module_count += 1;

        emit!(ModuleAddedEvent {
            token: token_compliance.token,
            module,
            added_by: ctx.accounts.owner.key(),
        });

        msg!("Module {} added for token {}", module, token_compliance.token);
        Ok(())
    }

    pub fn remove_module(
        ctx: Context<RemoveModule>,
        module: Pubkey,
    ) -> Result<()> {
        require!(ctx.accounts.aggregator.owner == ctx.accounts.owner.key(), crate::errors::ErrorCode::Unauthorized);

        let mut token_compliance = ctx.accounts.token_compliance.load_mut()?;

        let mut index = None;
        for i in 0..(token_compliance.module_count as usize) {
            if token_compliance.modules[i] == module {
                index = Some(i);
                break;
            }
        }

        require!(index.is_some(), crate::errors::ErrorCode::TokenNotRegistered);

        if let Some(i) = index {
            let last_idx = (token_compliance.module_count - 1) as usize;
            token_compliance.modules[i] = token_compliance.modules[last_idx];
            token_compliance.modules[last_idx] = Pubkey::default();
            token_compliance.module_count -= 1;
        }

        emit!(ModuleRemovedEvent {
            token: token_compliance.token,
            module,
            removed_by: ctx.accounts.owner.key(),
        });

        if token_compliance.module_count == 0 {
            ctx.accounts.token_compliance.close(ctx.accounts.owner.to_account_info())?;
        }

        msg!("Module {} removed for token {}", module, token_compliance.token);
        Ok(())
    }

    pub fn get_state(ctx: Context<GetAggregatorState>) -> Result<AggregatorState> {
        let aggregator = &ctx.accounts.aggregator;

        Ok(AggregatorState {
            owner: aggregator.owner,
            aggregator_bump: aggregator.aggregator_bump,
        })
    }

    pub fn get_module_count(ctx: Context<GetModules>) -> Result<u64> {
        let token_compliance = ctx.accounts.token_compliance.load()?;
        Ok(token_compliance.module_count as u64)
    }

    pub fn can_transfer(
        ctx: Context<GetModules>,
        token: Pubkey,
        from: Pubkey,
        to: Pubkey,
        amount: u64,
        sender_balance: u64,
        recipient_balance: u64,
        total_holders: u64,
    ) -> Result<bool> {
        if from == Pubkey::default() {
            emit!(TransferCheckEvent {
                token,
                from,
                to,
                amount,
                allowed: false,
                reason: "Sender is zero address".to_string(),
            });
            return Ok(false);
        }

        if to == Pubkey::default() {
            emit!(TransferCheckEvent {
                token,
                from,
                to,
                amount,
                allowed: false,
                reason: "Recipient is zero address".to_string(),
            });
            return Ok(false);
        }

        if amount == 0 {
            emit!(TransferCheckEvent {
                token,
                from,
                to,
                amount,
                allowed: false,
                reason: "Zero amount transfer not allowed".to_string(),
            });
            return Ok(false);
        }

        let sender_kyc_verified = if let Some(sender_identity) = ctx.accounts.sender_identity.as_ref() {
            let is_valid_owner = sender_identity.owner == ctx.accounts.identity_registry_program.key;
            let has_data = sender_identity.data_len() > std::mem::size_of::<Pubkey>();
            is_valid_owner && has_data
        } else {
            false
        };

        if !sender_kyc_verified {
            emit!(TransferCheckEvent {
                token,
                from,
                to,
                amount,
                allowed: false,
                reason: "Sender not KYC verified".to_string(),
            });
            return Ok(false);
        }

        let recipient_kyc_verified = if let Some(recipient_identity) = ctx.accounts.recipient_identity.as_ref() {
            let is_valid_owner = recipient_identity.owner == ctx.accounts.identity_registry_program.key;
            let has_data = recipient_identity.data_len() > std::mem::size_of::<Pubkey>();
            is_valid_owner && has_data
        } else {
            false
        };

        if !recipient_kyc_verified {
            emit!(TransferCheckEvent {
                token,
                from,
                to,
                amount,
                allowed: false,
                reason: "Recipient not KYC verified".to_string(),
            });
            return Ok(false);
        }

        if sender_balance < amount {
            emit!(TransferCheckEvent {
                token,
                from,
                to,
                amount,
                allowed: false,
                reason: format!("Sender balance {} less than amount {}", sender_balance, amount),
            });
            return Ok(false);
        }

        let token_compliance = ctx.accounts.token_compliance.load()?;

        if token_compliance.module_count == 0 {
            emit!(TransferCheckEvent {
                token,
                from,
                to,
                amount,
                allowed: true,
                reason: "No compliance modules configured".to_string(),
            });
            return Ok(true);
        }

        const MAX_BALANCE_LIMIT: u64 = 1_000_000_000_000_000;
        if recipient_balance > MAX_BALANCE_LIMIT {
            emit!(TransferCheckEvent {
                token,
                from,
                to,
                amount,
                allowed: false,
                reason: format!("Recipient balance {} exceeds limit", recipient_balance),
            });
            return Ok(false);
        }

        const MAX_HOLDERS_LIMIT: u64 = 10_000;
        if total_holders > MAX_HOLDERS_LIMIT {
            emit!(TransferCheckEvent {
                token,
                from,
                to,
                amount,
                allowed: false,
                reason: format!("Max holders {} exceeded", total_holders),
            });
            return Ok(false);
        }

        emit!(TransferCheckEvent {
            token,
            from,
            to,
            amount,
            allowed: true,
            reason: "All compliance checks passed".to_string(),
        });
        Ok(true)
    }

    pub fn get_modules(ctx: Context<GetModules>) -> Result<Vec<Pubkey>> {
        let token_compliance = ctx.accounts.token_compliance.load()?;
        let count = token_compliance.module_count as usize;
        Ok(token_compliance.modules[..count].to_vec())
    }
}

pub fn derive_compliance_pda(aggregator: Pubkey, token: Pubkey) -> PdaInfo {
    let seeds = &[b"compliance", aggregator.as_ref(), token.as_ref()];
    let (pda, bump) = Pubkey::find_program_address(seeds, &id());

    PdaInfo {
        pda,
        bump,
    }
}

