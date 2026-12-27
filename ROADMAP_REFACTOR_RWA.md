# 🛠️ Roadmap de Refactorización Arquitectónica: Migración a SPL Token-2022 Nativo

**Versión del Documento:** 3.0.0 (Reescritura Arquitectónica)  
**Fecha:** 27 de Diciembre de 2026  
**Alcance:** Repositorio `aegis-rwa` (Programas Anchor Solana + Frontend Next.js)  
**Objetivo:** Eliminar la lógica de token custom insegura, erradicar el almacenamiento de PII on-chain y adoptar los estándares oficiales de Solana (`spl-token-2022` + `spl-transfer-hook-interface`) integrados con la verificación de identidad de Cosmos.

---

## 📑 Tabla de Contenidos

1. [Resumen Ejecutivo y Justificación](#1-resumen-ejecutivo-y-justificación)
2. [Matriz de Eliminación y Cambios de Dependencias](#2-matriz-de-eliminación-y-cambios-de-dependencias)
3. [Fase 0: Demolición y Limpieza de Código](#3-fase-0-demolición-y-limpieza-de-código)
4. [Fase 1: Implementación del Token Manager (SPL Token-2022)](#4-fase-1-implementación-del-token-manager-spl-token-2022)
5. [Fase 2: Capa de Verificación de Identidad (Merkle Proof)](#5-fase-2-capa-de-verificación-de-identidad-merkle-proof)
6. [Fase 3: Reescritura del Compliance Hook (Interfaz Oficial)](#6-fase-3-reescritura-del-compliance-hook-interfaz-oficial)
7. [Fase 4: Refactorización del Frontend (Next.js)](#7-fase-4-refactorización-del-frontend-nextjs)
8. [Fase 5: Testing, Seguridad y Despliegue](#8-fase-5-testing-seguridad-y-despliegue)
9. [Criterios de Aceptación Globales](#9-criterios-de-aceptación-globales)

---

## 1. Resumen Ejecutivo y Justificación

El código actual de `aegis-rwa` intenta reinventar un estándar de token y almacena datos sensibles on-chain, lo que genera vulnerabilidades críticas (sustitución de cuentas) y violaciones regulatorias (GDPR). 

**La solución no es parchar, es reemplazar.** Este roadmap detalla la transición hacia:
1. **SPL Token-2022 Nativo**: Usar el programa oficial de Solana para balances, mint y burn, habilitando la extensión `TransferHook`.
2. **Identidad Stateless en Solana**: Eliminar todo rastro de PII. Solana solo almacenará un `Merkle Root` actualizado por un relayer desde Cosmos, y verificará pruebas criptográficas (Merkle Proofs).
3. **Hook Seguro**: Implementar `spl-transfer-hook-interface` con validaciones estrictas de Anchor (`owner = program_id`), eliminando la deserialización manual insegura de `AccountInfo`.

---

## 2. Matriz de Eliminación y Cambios de Dependencias

### 2.1. Código a Eliminar (Demolición)

| Archivo / Módulo | Acción | Justificación |
|------------------|--------|---------------|
| `solana-rwa/src/states.rs` (TokenState, BalanceAccount) | 🗑️ **Eliminar** | Reemplazado por cuentas nativas de SPL Token-2022. |
| `solana-rwa/src/lib.rs` (instrucciones `mint`, `burn`, `transfer` custom) | 🗑️ **Eliminar** | Reemplazado por CPIs a `spl-token-2022::ID`. |
| `identity-registry/src/lib.rs` (`register_identity_with_data`, `update_identity`) | 🗑️ **Eliminar** | Viola ADR-009. Almacena PII (`name`, `identity_data`) on-chain. |
| `identity-registry/src/states.rs` (campos `name`, `symbol`, `identity_data`, `metadata_uri`) | 🗑️ **Eliminar** | Reducción de superficie de ataque y costo de rent. |
| `compliance-hook/src/lib.rs` (lógica de `try_from_slice` manual en `AccountInfo`) | 🗑️ **Eliminar** | Vulnerabilidad crítica de sustitución de cuentas. |
| `web/src/app/deploy` y `web/src/app/manage` (UI de token custom) | 🗑️ **Eliminar** | Obsoleto. La gestión de tokens ahora es vía SPL estándar. |

### 2.2. Dependencias a Modificar (`solana-rwa/Cargo.toml`)

```toml
# REMOVER:
# (Ninguna dependencia específica se elimina, pero se deja de usar la lógica interna que las justificaba)

# AGREGAR / ACTUALIZAR:
[workspace.dependencies]
anchor-lang = "0.30.1"
anchor-spl = "0.30.1"
# Nuevas dependencias críticas para el estándar
spl-token-2022 = "1.0.0"
spl-transfer-hook-interface = "0.6.3" # Verificar versión compatible con anchor-spl 0.30.1
spl-associated-token-account = "3.0.2"
solana-program = "1.18.18"
```

---

## 3. Fase 0: Demolición y Limpieza de Código

**Duración:** 2 días  
**Objetivo:** Preparar el repositorio para la nueva arquitectura eliminando el código tóxico y obsoleto.

### 3.1. Acciones de Limpieza
1. Eliminar los archivos y funciones listados en la Matriz de Eliminación (Sección 2.1).
2. En `identity-registry`, dejar **solo** la estructura base que mapea `wallet -> identity_pubkey` (sin strings), o deprecado completamente si se migra todo a `identity-verifier`.
3. Ejecutar `cargo clean` y verificar que el workspace compila (aunque falten implementaciones, no debe haber errores de sintaxis por archivos faltantes).

### 3.2. Criterios de Aceptación (Fase 0)
- [ ] `cargo build --workspace` no arroja errores de "file not found" o módulos inexistentes.
- [ ] Cero referencias a `BalanceAccount`, `TokenState` o `identity_data` en el código fuente.
- [ ] `cargo clippy --workspace -- -D warnings` pasa sin errores (ignorando temporalmente los `TODO` de las nuevas implementaciones).

---

## 4. Fase 1: Implementación del Token Manager (SPL Token-2022)

**Duración:** 5 días  
**Objetivo:** Reemplazar la lógica custom de token por un wrapper seguro que inicializa y gestiona un Mint nativo de SPL Token-2022 con la extensión `TransferHook`.

### 4.1. Nueva Estructura de `solana-rwa`
El programa ya no gestiona balances. Solo gestiona **autoridades** y **configuración**.

**Instrucciones Nuevas:**
1. `initialize_rwa_mint`: 
   - Crea una cuenta Mint nativa de `spl-token-2022`.
   - Inicializa la extensión `TransferHook` apuntando al `program_id` de `compliance-hook`.
   - Establece `mint_authority` y `freeze_authority` como PDAs controladas por el programa (para luego transferirse a Multisig).
2. `mint_tokens`: Realiza un CPI a `spl_token_2022::instruction::mint_to`.
3. `burn_tokens`: Realiza un CPI a `spl_token_2022::instruction::burn`.
4. `freeze_account` / `unfreeze_account`: CPIs a `spl_token_2022::instruction::freeze_account`.

### 4.2. Ejemplo de Inicialización Segura
```rust
use anchor_spl::token_2022::{
    self, 
    extension::transfer_hook::TransferHook,
    Mint, Token2022
};
use spl_transfer_hook_interface::instruction::initialize_transfer_hook;

pub fn initialize_rwa_mint(ctx: Context<InitializeRwaMint>, decimals: u8) -> Result<()> {
    // 1. Inicializar Mint nativo
    token_2022::initialize_mint(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            token_2022::InitializeMint {
                mint: ctx.accounts.mint.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
        ),
        decimals,
        &ctx.accounts.mint_authority.key(),
        Some(&ctx.accounts.freeze_authority.key()),
    )?;

    // 2. Inicializar extensión Transfer Hook
    initialize_transfer_hook(
        &ctx.accounts.mint.key(),
        &ctx.accounts.mint_authority.key(),
        &ctx.accounts.compliance_hook_program.key(), // ← Aquí se vincula el hook
        &[&ctx.accounts.mint.key().to_bytes()],
    )?;

    Ok(())
}
```

### 4.3. Criterios de Aceptación (Fase 1)
- [ ] El programa compila con las nuevas dependencias de `spl-token-2022`.
- [ ] Prueba de integración (`solana-program-test`) que demuestra que un Mint creado tiene la extensión `TransferHook` activa.
- [ ] Las instrucciones de Mint/Burn fallan correctamente si el firmante no es la `mint_authority` PDA.

---

## 5. Fase 2: Capa de Verificación de Identidad (Merkle Proof)

**Duración:** 4 días  
**Objetivo:** Crear un programa ligero que valide que una wallet pertenece al conjunto de identidades aprobadas por Cosmos, sin almacenar PII.

### 5.1. Nuevo Programa: `identity-verifier`
**Estado (PDA `seeds = [b"merkle_root"]`):**
```rust
#[account]
pub struct MerkleRootState {
    pub root: [u8; 32],
    pub last_updated: i64,
    pub bump: u8,
}
```

**Instrucciones:**
1. `update_root`: Solo la autoridad (relayer permissionado desde Cosmos) puede actualizar el `root`.
2. `verify_proof`: 
   - Inputs: `leaf: Pubkey` (la wallet del usuario), `proof: Vec<[u8; 32]>`.
   - Lógica: Recalcula el root a partir del `leaf` y el `proof` usando `solana_program::keccak::hash` (o SHA256).
   - Output: `bool` (true si el root calculado coincide con el `root` almacenado en la PDA).

### 5.2. Optimización de Compute Units (CU)
La verificación de un árbol Merkle de profundidad 20 requiere ~20 operaciones de hash. En Solana, esto consume aproximadamente **15,000 - 20,000 CU**, lo cual es perfectamente viable dentro del límite del Transfer Hook.

### 5.3. Criterios de Aceptación (Fase 2)
- [ ] El programa `identity-verifier` rechaza actualizaciones de root de cuentas no autorizadas.
- [ ] Prueba unitaria que genera un árbol Merkle en Rust (off-chain), crea una prueba, y el programa on-chain la valida como `true`.
- [ ] Prueba unitaria que altera un solo byte del `proof` y el programa on-chain la valida como `false`.
- [ ] Cero almacenamiento de strings o datos personales en cualquier cuenta de este programa.

---

## 6. Fase 3: Reescritura del Compliance Hook (Interfaz Oficial)

**Duración:** 5 días  
**Objetivo:** Implementar el hook usando la interfaz oficial, eliminando las vulnerabilidades de deserialización manual.

### 6.1. Contexto Seguro con Anchor
En lugar de `AccountInfo` genéricos, usaremos restricciones estrictas de Anchor para prevenir la sustitución de cuentas.

```rust
use spl_transfer_hook_interface::onchain::add_extra_accounts_for_execute_cpi;
use anchor_spl::token_2022::Token2022;

#[derive(Accounts)]
pub struct ExecuteTransferHook<'info> {
    #[account(
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, ConfigAccount>,

    #[account(
        seeds = [b"merkle_root"],
        bump,
        owner = identity_verifier::ID // ← CRÍTICO: Previene sustitución de cuentas
    )]
    pub merkle_root: Account<'info, identity_verifier::MerkleRootState>,

    // Cuentas requeridas por la interfaz de Token-2022
    #[account(mut)]
    pub source_token: AccountInfo<'info>,
    #[account(mut)]
    pub destination_token: AccountInfo<'info>,
    pub mint: AccountInfo<'info>,
    #[account(constraint = token_program.key() == &spl_token_2022::ID)]
    pub token_program: Program<'info, Token2022>,
    
    // El validador de identidad (CPI target)
    pub identity_verifier_program: Program<'info, identity_verifier::program::IdentityVerifier>,
}
```

### 6.2. Lógica del Hook (`execute`)
1. **Verificar Pausa**: Si `config.paused`, retornar `ErrorCode::TransferPaused`.
2. **Extraer Proof**: Leer la prueba Merkle de los `transfer_hook_data` (pasados por el cliente en la instrucción de transferencia).
3. **CPI a `identity-verifier`**: Llamar a la instrucción `verify_proof` pasando el `source_token.owner` como `leaf`.
4. **Validar Destinatario (Opcional pero recomendado)**: Verificar también el `destination_token.owner` si la política de compliance lo exige.
5. **Retornar**: `Ok(())` si todo pasa, `Err(ErrorCode::KycNotVerified)` si falla.

### 6.3. Criterios de Aceptación (Fase 3)
- [ ] El hook compila con `#[interface(spl_transfer_hook_interface::execute)]`.
- [ ] Prueba de integración que intenta pasar una cuenta `merkle_root` falsa (con owner incorrecto) y el hook falla con `ConstraintOwner` antes de ejecutar cualquier lógica.
- [ ] El consumo de CU del hook completo (incluyendo CPI de verificación Merkle) es **< 50,000 CU** (medido con `solana compute-budget`).
- [ ] Se elimina todo uso de `try_from_slice` manual en `AccountInfo` dentro del hook.

---

## 7. Fase 4: Refactorización del Frontend (Next.js)

**Duración:** 5 días  
**Objetivo:** Alinear la interfaz de usuario con la nueva arquitectura, eliminando flujos obsoletos y añadiendo la vinculación de identidad Cosmos.

### 7.1. Eliminación de UI Obsoleta
- Borrar componentes y rutas relacionadas con `deploy` (creación de token custom) y `register-identity` (formularios de PII).

### 7.2. Nuevo Flujo: "Vincular Identidad Cosmos"
1. El usuario conecta su wallet de Solana (Phantom) en la UI.
2. La UI llama a una API (o usa el SDK de Cosmos local) para obtener la `MerkleProof` de esa dirección de wallet, basada en el `current_merkle_root` de Cosmos.
3. La UI prepara una transacción en Solana. Dado que el hook necesita la prueba, la UI debe usar la instrucción de transferencia de SPL Token-2022 e inyectar la prueba en el campo `transfer_hook_data` (o usar una instrucción wrapper que el programa `solana-rwa` proporcione para facilitar esto al usuario).

### 7.3. Integración con `@solana/spl-token`
Reemplazar las llamadas al IDL custom de `solana-rwa` para transferencias por llamadas nativas:
```typescript
import { createTransferCheckedInstruction, getAssociatedTokenAddress } from "@solana/spl-token";

// El hook se dispara automáticamente al usar createTransferCheckedInstruction 
// si el mint tiene la extensión TransferHook configurada.
const instruction = createTransferCheckedInstruction(
  sourceAta,
  mintPubkey,
  destinationAta,
  ownerPubkey,
  amount,
  decimals,
  [], // Signers
  transferHookData // ← Aquí se inyecta la Merkle Proof serializada
);
```

### 7.4. Criterios de Aceptación (Fase 4)
- [ ] La aplicación Next.js compila (`pnpm build`) sin errores de TypeScript.
- [ ] El flujo E2E permite a un usuario con una wallet válida en el Merkle Root de Cosmos realizar una transferencia exitosa en Solana.
- [ ] El flujo E2E bloquea y muestra un error claro ("Compliance Check Failed") si la wallet no tiene una prueba Merkle válida.
- [ ] No existen formularios que soliciten nombre, documento o datos personales en el frontend de Solana.

---

## 8. Fase 5: Testing, Seguridad y Despliegue

**Duración:** 4 días  
**Objetivo:** Garantizar que la refactorización no introdujo regresiones y es apta para auditoría.

### 8.1. Testing Integral
1. **Unit Tests (Rust)**: Pruebas exhaustivas de `verify_proof` con vectores de prueba conocidos (ej. del RFC de Merkle Trees).
2. **Integration Tests (solana-program-test)**:
   - Escenario 1: Transferencia válida con proof correcta → Éxito.
   - Escenario 2: Transferencia con proof de otra wallet → Fallo (`KycNotVerified`).
   - Escenario 3: Transferencia con root desactualizado (simulado) → Fallo.
3. **Fuzzing (Trident)**: Fuzzear la instrucción `verify_proof` y el `execute` del hook con datos aleatorios para asegurar que no hay pánicos por desbordamiento o deserialización.

### 8.2. Auditoría de Seguridad Pre-Despliegue
- Ejecutar `cargo audit` y resolver cualquier vulnerabilidad en dependencias.
- Ejecutar `cargo clippy --workspace -- -D warnings`.
- Revisar que todas las autoridades (`mint_authority`, `freeze_authority`, `update_root_authority`) estén configuradas para ser transferidas a una cuenta Multisig (Squads) inmediatamente después del despliegue.

### 8.3. Criterios de Aceptación (Fase 5)
- [ ] Cobertura de pruebas (test coverage) > 85% en los programas `solana-rwa`, `identity-verifier` y `compliance-hook`.
- [ ] 0 vulnerabilidades críticas/altas en `cargo audit`.
- [ ] El pipeline de CI/CD (GitHub Actions) ejecuta build, test, clippy y audit exitosamente en cada PR.
- [ ] Documentación de despliegue (`docs/deployment.md`) actualizada con los pasos para inicializar el Mint con la extensión Hook y transferir autoridades a Multisig.

---

## 9. Criterios de Aceptación Globales del Proyecto

Para considerar esta refactorización como **completada y lista para producción**, el sistema debe cumplir **todos** los siguientes puntos:

1. **Cumplimiento Estricto de Estándares**: No existe lógica custom de balances. Todas las operaciones de token usan CPIs a `spl-token-2022::ID`.
2. **Privacidad Garantizada (ADR-009)**: Cero bytes de datos personales (PII) se almacenan en ninguna cuenta de Solana. La identidad se maneja exclusivamente mediante criptografía (Merkle Proofs).
3. **Seguridad del Hook**: El `compliance-hook` utiliza restricciones de cuenta de Anchor (`owner = ...`) y la interfaz oficial `spl-transfer-hook-interface`. Es inmune a ataques de sustitución de cuentas.
4. **Eficiencia**: El costo de Compute Units (CU) de una transferencia con verificación de identidad es predecible y **< 60,000 CU**.
5. **Coherencia Frontend**: La UI refleja la arquitectura real: no hay creación de tokens custom ni registro de PII, solo gestión de autoridades y vinculación de identidad Cosmos.

---

## 🎯 Próximos Pasos Inmediatos (Día 1)

1. **Crear Branch**: `git checkout -b refactor/spl-token-2022-merkle-identity`
2. **Ejecutar Fase 0**: Eliminar físicamente los archivos y funciones listados en la matriz de demolición.
3. **Actualizar `Cargo.toml`**: Añadir las dependencias de `spl-token-2022` y `spl-transfer-hook-interface`.
4. **Validar Compilación**: Asegurar que el esqueleto limpio compila antes de empezar a escribir la nueva lógica de la Fase 1.

Este roadmap transforma `aegis-rwa` de un prototipo con deudas técnicas críticas en una implementación de referencia (reference implementation) para la tokenización institucional segura en Solana.
