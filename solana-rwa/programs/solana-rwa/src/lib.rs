use anchor_lang::prelude::*;

pub mod ids;
pub mod constants;
pub mod states;
pub mod events;
pub mod errors;
pub mod pdas;
pub mod tests;

declare_id!("CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp");

pub use constants::MAX_SUPPLY;
// TOKEN MIGRATION NOTE: TokenState and BalanceAccount have been removed
// They are custom implementations that violate SPL Token-2022 standards.
// Migration to native SPL Token-2022 accounts planned for Phase 1.
pub use states::{FrozenAccount, AgentAccount, SupplyInfo, ACCOUNT_FROZEN, ACCOUNT_ACTIVE};
pub use events::{OwnerTransferredEvent, TokensMintedEvent, AccountFrozenEvent, AccountUnfrozenEvent, FreezeAuthorityTransferredEvent, AgentAddedEvent, AgentRemovedEvent};
pub use errors::ErrorCode;
pub use pdas::{derive_frozen_pda, derive_agent_pda};
// derive_balance_pda removed - BalanceAccount eliminated

#[program]
pub mod solana_rwa {
    use super::*;

    #[derive(Accounts)]
    #[instruction(name: String, symbol: String, decimals: u8, token_id: String)]
    pub struct Initialize<'info> {
        #[account(mut)]
        pub payer: Signer<'info>,

        #[account(
            init,
            payer = payer,
            seeds = [b"token", payer.key().as_ref()],
            bump,
            space = 8 + std::mem::size_of::<TokenState>()
        )]
        pub token: AccountLoader<'info, TokenState>,

        pub system_program: Program<'info, System>,
    }

    #[derive(Accounts)]
    pub struct Mint<'info> {
        #[account(
            mut,
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,

        pub agent: Signer<'info>,

        #[account(
            seeds = [b"agent", token.key().as_ref(), agent.key().as_ref()],
            bump,
        )]
        pub agent_account: AccountLoader<'info, AgentAccount>,

        /// CHECK: Recipient wallet account validated via balance account seeds
        pub recipient: AccountInfo<'info>,
        #[account(
            mut,
            seeds = [b"balance", token.key().as_ref(), recipient.key().as_ref()],
            bump,
        )]
        pub balance_account: AccountLoader<'info, BalanceAccount>,

        pub system_program: Program<'info, System>,
    }

    #[derive(Accounts)]
    pub struct Burn<'info> {
        #[account(
            mut,
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,

        pub agent: Signer<'info>,

        #[account(
            seeds = [b"agent", token.key().as_ref(), agent.key().as_ref()],
            bump,
        )]
        pub agent_account: AccountLoader<'info, AgentAccount>,

        #[account(mut)]
        pub sender: Signer<'info>,

        #[account(
            mut,
            seeds = [b"balance", token.key().as_ref(), sender.key().as_ref()],
            bump,
        )]
        pub balance_account: AccountLoader<'info, BalanceAccount>,

        pub system_program: Program<'info, System>,
    }

    #[derive(Accounts)]
    pub struct Transfer<'info> {
        #[account(
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,

        pub from: Signer<'info>,

        #[account(
            mut,
            seeds = [b"balance", token.key().as_ref(), from.key().as_ref()],
            bump,
        )]
        pub from_balance: AccountLoader<'info, BalanceAccount>,

        /// CHECK: Receiver wallet account validated via to_balance account seeds
        pub receiver: AccountInfo<'info>,
        #[account(
            mut,
            seeds = [b"balance", token.key().as_ref(), receiver.key().as_ref()],
            bump,
        )]
        pub to_balance: AccountLoader<'info, BalanceAccount>,

        pub from_frozen: Option<AccountLoader<'info, FrozenAccount>>,

        pub to_frozen: Option<AccountLoader<'info, FrozenAccount>>,

        pub system_program: Program<'info, System>,
    }

    #[derive(Accounts)]
    pub struct AddAgent<'info> {
        #[account(
            mut,
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,

        #[account(mut)]
        pub payer: Signer<'info>,

        /// CHECK: New agent wallet account validated via agent account seeds
        pub new_agent: AccountInfo<'info>,

        #[account(
            init,
            payer = payer,
            seeds = [b"agent", token.key().as_ref(), new_agent.key().as_ref()],
            bump,
            space = 8 + std::mem::size_of::<AgentAccount>()
        )]
        pub agent_account: AccountLoader<'info, AgentAccount>,

        pub system_program: Program<'info, System>,
    }

    #[derive(Accounts)]
    pub struct RemoveAgent<'info> {
        #[account(
            mut,
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,

        pub payer: Signer<'info>,

        /// CHECK: Agent wallet account validated via agent account seeds
        pub agent_to_remove: AccountInfo<'info>,

        #[account(
            mut,
            seeds = [b"agent", token.key().as_ref(), agent_to_remove.key().as_ref()],
            bump,
            close = payer
        )]
        pub agent_account: AccountLoader<'info, AgentAccount>,
    }

    #[derive(Accounts)]
    pub struct GetSupplyInfo<'info> {
        #[account(
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,
    }

    #[derive(Accounts)]
    pub struct TransferOwner<'info> {
        #[account(
            mut,
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,

        pub current_owner: Signer<'info>,
    }

    #[derive(Accounts)]
    pub struct FreezeAccount<'info> {
        #[account(
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,

        /// Authority performing the freeze (must be freeze_authority)
        pub authority: Signer<'info>,

        /// Wallet to freeze/unfreeze (used for PDA derivation)
        /// CHECK: Wallet address
        pub wallet_to_freeze: AccountInfo<'info>,
        /// Frozen status PDA (will be created if not exists)
        #[account(
            mut,
            seeds = [b"frozen", token.key().as_ref(), wallet_to_freeze.key().as_ref()],
            bump,
        )]
        pub frozen_account: AccountLoader<'info, FrozenAccount>,

        /// System program for account creation
        pub system_program: Program<'info, System>,
    }

    /// UnfreezeAccount instruction - unfreezes a specific account
    #[derive(Accounts)]
    pub struct UnfreezeAccount<'info> {
        /// Token state account
        /// Seeds: [b"token", owner]
        #[account(
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,

        /// Authority performing the unfreeze
        pub authority: Signer<'info>,

        /// CHECK: Wallet to unfreeze (used for PDA derivation)
        pub wallet_to_freeze: AccountInfo<'info>,

        /// Frozen status PDA (must exist to be modified)
        #[account(
            mut,
            seeds = [b"frozen", token.key().as_ref(), wallet_to_freeze.key().as_ref()],
            bump = frozen_account.load()?.bump,
        )]
        pub frozen_account: AccountLoader<'info, FrozenAccount>,
    }

    /// TransferFreezeAuthority instruction - transfers the freeze authority
    #[derive(Accounts)]
    pub struct TransferFreezeAuthority<'info> {
        /// Token state account (freeze_authority field will be modified)
        /// Seeds: [b"token", owner]
        #[account(
            mut,
            seeds = [b"token", token.load()?.owner.as_ref()],
            bump = token.load()?.bump,
        )]
        pub token: AccountLoader<'info, TokenState>,
        
        /// Current freeze authority (must sign to authorize transfer)
        pub current_freeze_authority: Signer<'info>,
    }

    // =================================================================
    // INSTRUCTION HANDLERS
    // =================================================================

    /// Initialize a new token
    pub fn initialize(ctx: Context<Initialize>, name: String, symbol: String, decimals: u8, token_id: String) -> Result<()> {
        let mut token = ctx.accounts.token.load_mut()?;
        
        msg!("Token initialized: {} ({}) with {} decimals, id: {}", name, symbol, decimals, token_id);

        token.owner = ctx.accounts.payer.key();
        token.freeze_authority = ctx.accounts.payer.key();
        crate::states::copy_str_to_bytes(&name, &mut token.name);
        crate::states::copy_str_to_bytes(&symbol, &mut token.symbol);
        crate::states::copy_str_to_bytes(&token_id, &mut token.token_id);
        token.decimals = decimals;
        token.total_supply = 0;
        token.bump = ctx.bumps.token;

        Ok(())
    }

    /// Mint new tokens
    pub fn mint(ctx: Context<Mint>, amount: u64) -> Result<()> {
        let mut token = ctx.accounts.token.load_mut()?;
        let mut balance_account = ctx.accounts.balance_account.load_mut()?;

        require!(token.owner == ctx.accounts.agent.key(), ErrorCode::Unauthorized);
        require!(amount > 0, ErrorCode::InvalidAmount);

        let new_supply = token.total_supply.checked_add(amount)
            .ok_or(ErrorCode::SupplyOverflow)?;
        require!(new_supply <= MAX_SUPPLY, ErrorCode::SupplyExceeded);

        token.total_supply = new_supply;

        // Initialize balance account if zero balance (using pubkey check as default wallet is 0)
        if balance_account.wallet == Pubkey::default() {
            balance_account.wallet = ctx.accounts.recipient.key();
        }
        balance_account.balance = balance_account.balance.checked_add(amount)
            .ok_or(ErrorCode::SupplyOverflow)?;

        emit!(TokensMintedEvent {
            to: balance_account.wallet,
            amount,
            total_supply: new_supply,
            minted_by: ctx.accounts.agent.key(),
        });

        msg!("Minted {} tokens to {}. New total supply: {}", amount, balance_account.wallet, new_supply);
        Ok(())
    }

    /// Burn tokens
    pub fn burn(ctx: Context<Burn>, from: Pubkey, amount: u64) -> Result<()> {
        let mut token = ctx.accounts.token.load_mut()?;
        let mut balance_account = ctx.accounts.balance_account.load_mut()?;

        require!(token.owner == ctx.accounts.agent.key(), ErrorCode::Unauthorized);
        require!(balance_account.balance >= amount, ErrorCode::InsufficientBalance);

        balance_account.balance = balance_account.balance.checked_sub(amount)
            .ok_or(ErrorCode::InsufficientBalance)?;
        token.total_supply = token.total_supply.saturating_sub(amount);

        msg!("Burned {} tokens from {}", amount, from);
        Ok(())
    }

    /// Transfer tokens
    pub fn transfer(ctx: Context<Transfer>, amount: u64) -> Result<()> {
        let _token = ctx.accounts.token.load()?;
        let mut from_balance = ctx.accounts.from_balance.load_mut()?;
        let mut to_balance = ctx.accounts.to_balance.load_mut()?;
        let from_key = ctx.accounts.from.key();
        let to_key = ctx.accounts.receiver.key();

        // P0-1: Verify frozen status for both from and to accounts
        if let Some(from_frozen) = ctx.accounts.from_frozen.as_ref() {
            let frozen_data = from_frozen.load()?;
            require!(
                frozen_data.frozen != ACCOUNT_FROZEN,
                ErrorCode::AccountFrozen
            );
        }

        if let Some(to_frozen) = ctx.accounts.to_frozen.as_ref() {
            let frozen_data = to_frozen.load()?;
            require!(
                frozen_data.frozen != ACCOUNT_FROZEN,
                ErrorCode::AccountFrozen
            );
        }

        require!(amount > 0, ErrorCode::InvalidAmount);
        require!(from_balance.balance >= amount, ErrorCode::InsufficientBalance);

        // P1-5: Initialize to_balance if not yet initialized (wallet == Pubkey::default())
        if to_balance.wallet == Pubkey::default() {
            to_balance.wallet = to_key;
        }

        from_balance.balance = from_balance.balance.checked_sub(amount)
            .ok_or(ErrorCode::InsufficientBalance)?;
        to_balance.balance = to_balance.balance.checked_add(amount)
            .ok_or(ErrorCode::SupplyOverflow)?;

        msg!("Transferred {} tokens from {} to {}", amount, from_key, to_key);
        Ok(())
    }

    /// Freeze an account
    pub fn freeze_account(ctx: Context<FreezeAccount>, account: Pubkey) -> Result<()> {
        let token = ctx.accounts.token.load()?;
        let mut frozen_account = ctx.accounts.frozen_account.load_mut()?;

        require!(token.freeze_authority == ctx.accounts.authority.key(), ErrorCode::NotFreezeAuthority);

        if frozen_account.wallet == Pubkey::default() {
            frozen_account.wallet = account;
        }
        frozen_account.frozen = ACCOUNT_FROZEN;

        emit!(AccountFrozenEvent {
            account,
            frozen_by: ctx.accounts.authority.key(),
        });

        msg!("Account {} frozen by {}", account, ctx.accounts.authority.key());
        Ok(())
    }

    /// Unfreeze an account
    pub fn unfreeze_account(ctx: Context<UnfreezeAccount>, account: Pubkey) -> Result<()> {
        let token = ctx.accounts.token.load()?;

        require!(token.freeze_authority == ctx.accounts.authority.key(), ErrorCode::NotFreezeAuthority);

        let mut frozen_account = ctx.accounts.frozen_account.load_mut()?;
        frozen_account.frozen = ACCOUNT_ACTIVE;

        emit!(AccountUnfrozenEvent {
            account,
            unfrozen_by: ctx.accounts.authority.key(),
        });

        msg!("Account {} unfrozen by {}", account, ctx.accounts.authority.key());
        Ok(())
    }

    /// TransferOwner instruction handler
    pub fn transfer_owner(ctx: Context<TransferOwner>, new_owner: Pubkey) -> Result<()> {
        let mut token = ctx.accounts.token.load_mut()?;

        require!(token.owner == ctx.accounts.current_owner.key(), ErrorCode::Unauthorized);
        require!(token.owner != new_owner, ErrorCode::SameOwner);

        let old_owner = token.owner;
        token.owner = new_owner;

        emit!(OwnerTransferredEvent {
            old_owner,
            new_owner,
            transferred_by: ctx.accounts.current_owner.key(),
        });

        msg!("Token ownership transferred from {} to {}", old_owner, new_owner);
        Ok(())
    }

    /// TransferFreezeAuthority instruction handler
    pub fn transfer_freeze_authority(
        ctx: Context<TransferFreezeAuthority>,
        new_freeze_authority: Pubkey,
    ) -> Result<()> {
        let mut token = ctx.accounts.token.load_mut()?;

        require!(
            token.freeze_authority == ctx.accounts.current_freeze_authority.key(),
            ErrorCode::NotFreezeAuthority
        );

        require!(
            token.freeze_authority != new_freeze_authority,
            ErrorCode::SameFreezeAuthority
        );

        let old_freeze_authority = token.freeze_authority;
        token.freeze_authority = new_freeze_authority;

        emit!(FreezeAuthorityTransferredEvent {
            old_freeze_authority,
            new_freeze_authority,
            transferred_by: ctx.accounts.current_freeze_authority.key(),
        });

        msg!(
            "Freeze authority transferred from {} to {}",
            old_freeze_authority,
            new_freeze_authority
        );
        Ok(())
    }

    /// GetSupplyInfo query function
    pub fn get_supply_info(ctx: Context<GetSupplyInfo>) -> Result<SupplyInfo> {
        let token = ctx.accounts.token.load()?;
        
        let current_supply = token.total_supply;
        let remaining_supply = MAX_SUPPLY.checked_sub(current_supply)
            .ok_or(ErrorCode::SupplyOverflow)?;

        Ok(SupplyInfo {
            current_supply,
            max_supply: MAX_SUPPLY,
            remaining_supply,
        })
    }

    /// Add an agent
    pub fn add_agent(ctx: Context<AddAgent>, agent: Pubkey) -> Result<()> {
        let token = ctx.accounts.token.load()?;

        require!(token.owner == ctx.accounts.payer.key(), ErrorCode::Unauthorized);

        let mut agent_account = ctx.accounts.agent_account.load_init()?;
        agent_account.agent = agent;
        agent_account.bump = ctx.bumps.agent_account;

        emit!(AgentAddedEvent {
            token: ctx.accounts.token.key(),
            agent,
            added_by: ctx.accounts.payer.key(),
        });

        msg!("Agent added: {}", agent);
        Ok(())
    }

    /// Remove an agent
    pub fn remove_agent(ctx: Context<RemoveAgent>) -> Result<()> {
        let token = ctx.accounts.token.load()?;
        let agent_key = ctx.accounts.agent_account.load()?.agent;

        require!(token.owner == ctx.accounts.payer.key(), ErrorCode::Unauthorized);

        emit!(AgentRemovedEvent {
            token: ctx.accounts.token.key(),
            agent: agent_key,
            removed_by: ctx.accounts.payer.key(),
        });

        msg!("Agent removed: {}", agent_key);
        Ok(())
    }
}
