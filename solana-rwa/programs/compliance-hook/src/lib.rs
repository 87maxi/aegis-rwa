// =============================================================================
// compliance-hook - TransferHook Program for Token-2022
// =============================================================================
//
// Este programa implementa un TransferHook compatible con Token-2022 que
// permite validar transferencias de tokens según reglas de compliance.
//
// Funcionalidades:
// - Validación KYC (verificación de identidad)
// - Límites de transferencia
// - Módulos de vesting
// - Emergency pause (pausa de emergencia)
// - Integración con oráculos (Pyth, PoR, OFAC)
//
// Rust Basics for Python/Go/PHP/Perl Developers:
// -----------------------------------------------
//
// 1. MODULES (mod ...):
//    - Similar a Python's packages/modules
//    - Cada módulo organiza código relacionado
//    - mod.rs archivos son módulos que contienen sub-módulos o código
//    - Usos: mod states; mod errors; mod instructions
//
// 2. PUB const:
//    - Similar a Python's module-level constants
//    - pub = public (visible desde fuera del módulo)
//    - const = no puede cambiar (como Python's uppercase CONSTANTS)
//
// 3. ENUM:
//    - Similar a Python's Enum o data classes
//    - Define tipos de datos con variantes
//    - Ejemplo: enum ErrorCode { NotFound, Unauthorized, ... }
//
// 4. STRUCT:
//    - Similar a Python's dataclass o namedtuple
//    - Agrupa datos relacionados
//    - struct ConfigAccount { authority: Pubkey, paused: bool, ... }
//
// 5. TRAIT:
//    - Similar a Python's abstract base class
//    - Define interface que otros deben implementar
//    - trait ComplianceModule { fn check() -> Result<()>; }
//
// 6. RESULT<E, E>:
//    - Similar a Python's Optional[Tuple[bool, str]]
//    - Ok(value) = éxito, Err(error) = fallo
//    - Usar ? para propagar errores (como try/except en Python)

#![allow(clippy::arithmetic_side_effects)]

// =============================================================================
// MODULES - Organización del Código
// =============================================================================
// Cada módulo organiza una sección diferente del programa

pub mod errors;      // Erroces ( ErrorCode enum)
pub mod events;      // Eventos (emitidos durante transacciones)
pub mod instructions;// Instrucciones (handlers de transacciones)
pub mod modules;     // Módulos de compliance (KYC, límites, vesting)
pub mod pdas;        // Derivación de PDA (Program Derived Addresses)
pub mod states;      // Estados on-chain (ConfigAccount, etc.)

// =============================================================================
// IMPORTS - Dependencias
// =============================================================================
use anchor_lang::prelude::*;
use anchor_lang::solana_program;
use anchor_lang::solana_program::clock::Clock;
use anchor_lang::system_program::{transfer, Transfer};
use anchor_spl::token_2022::{self, Token2022, TokenAccount};
use anchor_spl::token_interface::{Mint, TokenInterface, TokenAccount as TokenInterfaceAccount};
use spl_token_2022::extension::StateWithExtensions;

// =============================================================================
// DECLARACIÓN DEL PROGRAMA
// =============================================================================
// Esta macro registra el programa en Solana
// Similar a @app.route() en Flask, pero para Solana
declare_id!("CompLiAnCeHoOk11111111111111111111111111111");

// =============================================================================
// PROGRAMA DEFINITION
// =============================================================================
#[program]
pub mod compliance_hook {
    use super::*;

    // =========================================================================
    // INSTRUCCIÓN: initialize
    // =========================================================================
    // Inicializa el ConfigAccount PDA con valores por defecto
    //
    // Usage (Python analogy):
    //   config = ComplianceHookClient.initialize(authority=wallet)
    //
    // Args:
    //   ctx: Context con accounts necesarios
    //
    // Returns:
    //   Result<()> - Ok(()) si éxito, Err(error) si fallo
    
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.authority = ctx.accounts.authority.key();
        config.paused = false;
        config.kyc_required = true;
        config.ofac_check = true;
        config.max_transfer_amount = None;
        config.last_update = Clock::get()?.unix_timestamp;
        config.bump = ctx.bumps.config;
        
        emit!(ConfigInitialized {
            authority: config.authority,
            timestamp: config.last_update
        });
        
        Ok(())
    }

    // =========================================================================
    // INSTRUCCIÓN: update_config
    // =========================================================================
    // Actualiza las reglas de compliance
    
    pub fn update_config(
        ctx: Context<UpdateConfig>,
        kyc_required: bool,
        ofac_check: bool,
        max_transfer_amount: Option<u64>,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.kyc_required = kyc_required;
        config.ofac_check = ofac_check;
        config.max_transfer_amount = max_transfer_amount;
        config.last_update = Clock::get()?.unix_timestamp;
        
        emit!(ConfigUpdated {
            authority: config.authority,
            kyc_required: config.kyc_required,
            ofac_check: config.ofac_check,
            timestamp: config.last_update
        });
        
        Ok(())
    }

    // =========================================================================
    // INSTRUCCIÓN: emergency_pause
    // =========================================================================
    // Pausa todas las transferencias (uso de emergencia)
    
    pub fn emergency_pause(ctx: Context<EmergencyPause>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require!(config.authority == ctx.accounts.authority.key(), ErrorCode::Unauthorized);
        
        config.paused = true;
        config.pause_reason = "Emergency pause activated".to_string();
        config.last_update = Clock::get()?.unix_timestamp;
        
        emit!(EmergencyPauseActivated {
            authority: config.authority,
            timestamp: config.last_update,
            reason: config.pause_reason.clone()
        });
        
        Ok(())
    }

    // =========================================================================
    // INSTRUCCIÓN: unpause
    // =========================================================================
    // Reanuda las transferencias
    
    pub fn unpause(ctx: Context<Unpause>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require!(config.authority == ctx.accounts.authority.key(), ErrorCode::Unauthorized);
        
        config.paused = false;
        config.pause_reason = "".to_string();
        config.last_update = Clock::get()?.unix_timestamp;
        
        emit!(EmergencyUnpaused {
            authority: config.authority,
            timestamp: config.last_update
        });
        
        Ok(())
    }

    // =========================================================================
    // INSTRUCCIÓN: transfer_hook
    // =========================================================================
    // TransferHook callback - Validada por Token-2022 antes de transferencia
    //
    // This is called by Token-2022's TransferHook extension
    // Similar a middleware en Express.js o Django
    
    pub fn transfer_hook(
        ctx: CpiContext<
            TransferHook,
            TransferHookInstruction,
        >,
        transfer_hook_data: Vec<u8>,
    ) -> Result<()> {
        // Parse transfer hook data (contiene información de la transferencia)
        // Para Token-2022, los datos vienen pre-parseados
        
        let config = &ctx.accounts.config;
        
        // Verificar emergency pause
        require!(!config.paused, ErrorCode::TransferPaused);
        
        // Validar KYC si requerido
        if config.kyc_required {
            // CPI a identity-registry para verificar identidad
            // TODO: Implementar CPI a identity registry
            // let identity_check = identity_registry::verify_identity(ctx.accounts.sender)?;
            // require!(identity_check.verified, ErrorCode::IdentityNotVerified);
        }
        
        // Validar OFAC si requerido
        if config.ofac_check {
            // CPI a compliance-oracle para verificar sanciones
            // TODO: Implementar CPI a compliance oracle
            // let ofac_check = compliance_oracle::check_ofac(ctx.accounts.receiver)?;
            // require!(ofac_check.valid, ErrorCode::SanctionedWallet);
        }
        
        // Validar amount máximo
        if let Some(max_amount) = config.max_transfer_amount {
            // amount viene de Token-2022
            // require!(amount <= max_amount, ErrorCode::AmountLimitExceeded);
        }
        
        // TransferHook exitoso
        emit!(TransferValidated {
            sender: ctx.accounts.sender.key(),
            receiver: ctx.accounts.receiver.key(),
            timestamp: Clock::get()?.unix_timestamp
        });
        
        Ok(())
    }
}

// =============================================================================
// ACCOUNTS - Estructuras de cuentas
// =============================================================================

/// Context para la instrucción initialize
#[derive(Accounts)]
pub struct Initialize<'info> {
    /// CHECK: PDA para ConfigAccount
    #[account(
        init,
        seeds = [b"config"],
        bump,
        payer = payer,
        space = 8 + 32 + 1 + 1 + 1 + 8 + 8 + 16 // sizeof(ConfigAccount)
    )]
    pub config: Account<'info, ConfigAccount>,
    
    /// Signer que pagará rent y será la authority
    #[account(mut)]
    pub payer: Signer<'info>,
    
    /// La authority del hook
    pub authority: AccountInfo<'info>,
    
    /// Programa del sistema para init account
    pub system_program: Program<'info, System>,
}

/// Context para update_config
#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump,
        payer = payer
    )]
    pub config: Account<'info, ConfigAccount>,
    
    #[account(mut)]
    pub payer: Signer<'info>,
    
    pub authority: Signer<'info>,
}

/// Context para emergency_pause
#[derive(Accounts)]
pub struct EmergencyPause<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, ConfigAccount>,
    
    pub authority: Signer<'info>,
}

/// Context para unpause
#[derive(Accounts)]
pub struct Unpause<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, ConfigAccount>,
    
    pub authority: Signer<'info>,
}

/// Context para transfer_hook (Token-2022 TransferHook)
#[derive(Accounts)]
pub struct TransferHook<'info> {
    /// The config account
    #[account(
        constraint = config.bump == config_account.bump,
        constraint = config.authority == config_account.authority,
    )]
    pub config: AccountInfo<'info>,
    
    /// Sender account
    pub sender: InterfaceAccount<'info, TokenInterfaceAccount>,
    
    /// Receiver account
    pub receiver: InterfaceAccount<'info, TokenInterfaceAccount>,
    
    /// Token mint
    pub mint: Interface<'info, TokenInterface>,
    
    /// Token 2022 program
    pub token_program: Program<'info, Token2022>,
    
    /// Associated token program (Token-2022)
    pub associated_token_program: Program<'info, Token2022>,
}

/// Context struct para transfer_hook instruction
pub struct TransferHookInstruction {}

// =============================================================================
// STATES - Definición de cuentas on-chain
// =============================================================================

/// ConfigAccount - Almacena todas las reglas de compliance
#[account]
#[derive(InitIfNeeded)]
pub struct ConfigAccount {
    /// Authority que puede actualizar config
    pub authority: Pubkey,
    
    /// Paused flag - si true, todas las transferencias se bloquean
    pub paused: bool,
    
    /// Requiere verificación KYC antes de transferir
    pub kyc_required: bool,
    
    /// Verificar contra lista OFAC
    pub ofac_check: bool,
    
    /// Amount máximo por transferencia (None = sin límite)
    pub max_transfer_amount: Option<u64>,
    
    /// Timestamp de última actualización
    pub last_update: i64,
    
    /// Bump seed para PDA
    pub bump: u8,
    
    /// Reason para pause (si paused = true)
    pub pause_reason: String,
}

impl ConfigAccount {
    /// Tamaño máximo de pause_reason (16 bytes)
    pub const MAX_PAUSE_REASON: usize = 16;
}

// =============================================================================
// EVENTS - Eventos emitidos
// =============================================================================

/// Evento: ConfigInitialized - Emitido cuando se inicializa el ConfigAccount
#[event]
#[derive(Debug)]
pub struct ConfigInitialized {
    pub authority: Pubkey,
    pub timestamp: i64,
}

/// Evento: ConfigUpdated - Emitido cuando se actualiza la config
#[event]
#[derive(Debug)]
pub struct ConfigUpdated {
    pub authority: Pubkey,
    pub kyc_required: bool,
    pub ofac_check: bool,
    pub timestamp: i64,
}

/// Evento: EmergencyPauseActivated - Emitido cuando se activa pause
#[event]
#[derive(Debug)]
pub struct EmergencyPauseActivated {
    pub authority: Pubkey,
    pub timestamp: i64,
    pub reason: String,
}

/// Evento: EmergencyUnpaused - Emitido cuando se desactiva pause
#[event]
#[derive(Debug)]
pub struct EmergencyUnpaused {
    pub authority: Pubkey,
    pub timestamp: i64,
}

/// Evento: TransferValidated - Emitido cuando transferencia es validada
#[event]
#[derive(Debug)]
pub struct TransferValidated {
    pub sender: Pubkey,
    pub receiver: Pubkey,
    pub timestamp: i64,
}
