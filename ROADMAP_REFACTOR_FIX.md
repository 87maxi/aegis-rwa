# 🗺️ Roadmap Maestro de Implementación: Refactorización SPL Token-2022 e Identidad Merkle

**Versión del Documento:** 4.0.0 (Definitivo)  
**Fecha:** 27 de Diciembre de 2026  
**Rama Objetivo:** `refactor/spl-token-2022-merkle-identity`  
**Alcance:** Programas Solana (`token-manager`, `identity-verifier`, `compliance-hook`) y Frontend Next.js.  

---

## 📑 Tabla de Contenidos
1. [Fase 0: Estabilización del Entorno y Dependencias](#fase-0-estabilización-del-entorno-y-dependencias)
2. [Fase 1: Token Manager Nativo (SPL Token-2022)](#fase-1-token-manager-nativo-spl-token-2022)
3. [Fase 2: Identity Verifier (Pruebas Merkle)](#fase-2-identity-verifier-pruebas-merkle)
4. [Fase 3: Compliance Hook Seguro (Refactorización Crítica)](#fase-3-compliance-hook-seguro-refactorización-crítica)
5. [Fase 4: Integración Frontend y Pruebas E2E](#fase-4-integración-frontend-y-pruebas-e2e)
6. [Fase 5: Hardening de Seguridad y Preparación para Auditoría](#fase-5-hardening-de-seguridad-y-preparación-para-auditoría)
7. [Matriz de Riesgos y Planes de Contingencia Globales](#7-matriz-de-riesgos-y-planes-de-contingencia-globales)

---

## Fase 0: Estabilización del Entorno y Dependencias
**Objetivo:** Resolver los bloqueos de compilación (`E0283`, conflictos de versiones) y establecer una base de código limpia y reproducible.

### Tópicos de Implementación
1. **Unificación de `Cargo.toml`:** Forzar `spl-token-2022 = "3.0.2"`, `spl-transfer-hook-interface = "0.6.3"`, y `spl-pod = "0.2.2"` en el `[workspace.dependencies]`. Eliminar cualquier referencia a `1.0.0`.
2. **Fijación del Toolchain:** Establecer `rustup default 1.79.0` (o `1.80.1`) para evitar el bug de inferencia de tipos con `wasm-bindgen`.
3. **Limpieza Forzada:** Ejecutar `rm Cargo.lock`, `cargo clean`, y `cargo update`.
4. **Eliminación de Código Muerto:** Borrar archivos obsoletos de `identity-registry` que contengan PII (`register_identity_with_data`) y limpiar `compliance-hook/src/oracles.rs` de structs duplicados.

### Criterios de Aceptación
- [ ] `cargo build --workspace` finaliza con **0 errores** y **0 warnings críticos**.
- [ ] `cargo clippy --workspace -- -D warnings` pasa limpiamente.
- [ ] El tamaño del binario de `compliance-hook` se reduce (verificable con `ls -lh target/deploy/`).

### ⚠️ Plan de Contingencia (Alternativas)
- **Si el error `E0283` persiste:** Aislar el entorno usando Docker con la imagen oficial `solanalabs/solana:v1.18.26`. Esto elimina cualquier conflicto con la instalación local de Rust del sistema operativo.
- **Si `cargo clean` no resuelve conflictos:** Eliminar manualmente el directorio `~/.cargo/registry/cache` y `~/.cargo/registry/src` relacionados con `spl-token` antes de volver a compilar.

---

## Fase 1: Token Manager Nativo (SPL Token-2022)
**Objetivo:** Reemplazar la lógica de token custom por un wrapper seguro que interactúe exclusivamente con el programa nativo `spl-token-2022`.

### Tópicos de Implementación
1. **`initialize_rwa_mint`:** Instrucción que crea un Mint nativo y, crucialmente, inicializa la extensión `TransferHook` apuntando al `program_id` de `compliance-hook`.
2. **`mint_tokens` / `burn_tokens`:** Implementación de CPIs (Cross-Program Invocations) a `spl_token_2022::instruction::mint_to` y `burn`.
3. **`freeze_account` / `unfreeze_account`:** CPIs a las instrucciones de congelamiento nativas, validando que el firmante sea la `freeze_authority` PDA.
4. **Eliminación de Estados Custom:** Borrar `TokenState` y `BalanceAccount` del código.

### Criterios de Aceptación
- [ ] Un Mint creado mediante `initialize_rwa_mint` muestra la extensión `TransferHook` activa al consultarse con `spl-token display`.
- [ ] Las pruebas de integración demuestran que un intento de mint sin la firma de la `mint_authority` PDA falla con `ConstraintSigner`.
- [ ] Cero referencias a lógica de balance custom en el programa `token-manager`.

### ⚠️ Plan de Contingencia (Alternativas)
- **Si la inicialización de la extensión Transfer Hook falla vía CPI:** Mover la inicialización del Mint y de la extensión a un script de despliegue en TypeScript (`@solana/spl-token`). El programa Rust `token-manager` se limitaría entonces únicamente a gestionar las autoridades (Multisig) y las operaciones de mint/burn.

---

## Fase 2: Identity Verifier (Pruebas Merkle)
**Objetivo:** Crear un programa stateless que valide la pertenencia a un conjunto de identidades aprobadas sin almacenar PII, cumpliendo con el ADR-009.

### Tópicos de Implementación
1. **Estado `MerkleRootState`:** PDA (`seeds = [b"merkle_root"]`) que almacena `root: [u8; 32]` y `last_updated: i64`.
2. **`update_root`:** Instrucción restringida exclusivamente a una cuenta `update_authority` (el relayer desde Cosmos). Incluye validación de intervalo mínimo (ej. 1 hora).
3. **`verify_proof`:** Función que toma `leaf` (la wallet del usuario), `index` y `proof: Vec<[u8; 32]>`. Utiliza `solana_program::keccak::hash` (o SHA-256) para reconstruir el root y compararlo con el almacenado.
4. **Utilidad Off-Chain:** Script en Rust/TypeScript para generar las pruebas Merkle a partir del árbol de Cosmos.

### Criterios de Aceptación
- [ ] `update_root` rechaza transacciones de cuentas que no sean la `update_authority`.
- [ ] `verify_proof` devuelve `true` para una prueba válida generada off-chain y `false` si se altera un solo byte del `proof` o del `leaf`.
- [ ] El consumo de Compute Units (CU) de `verify_proof` es **< 25,000 CU** (verificado con `solana program dump` o logs de test).
- [ ] Cero campos de tipo `String` o arrays de bytes con datos personales en cualquier cuenta del programa.

### ⚠️ Plan de Contingencia (Alternativas)
- **Si la verificación Merkle excede el límite de CU:** Reducir la profundidad máxima del árbol (`MAX_PROOF_DEPTH`) de 20 a 16 (soporta 65,536 identidades, suficiente para la fase inicial). Esto reduce las iteraciones del bucle de hash a la mitad, garantizando el límite de CU.

---

## Fase 3: Compliance Hook Seguro (Refactorización Crítica)
**Objetivo:** Reescribir el hook para eliminar la vulnerabilidad de sustitución de cuentas (`try_from_slice`) y cumplir con la interfaz oficial de Token-2022.

### Tópicos de Implementación
1. **Contexto Seguro:** Definir `merkle_root: Account<'info, identity_verifier::MerkleRootState>` con la restricción explícita `owner = identity_verifier::ID`.
2. **Parsing de `transfer_hook_data`:** Extraer de forma segura el `leaf`, `index` y `proof` del vector de bytes `transfer_hook_data` inyectado por el cliente.
3. **Validación de Sender:** Asegurar que el `leaf` extraído coincida exactamente con `ctx.accounts.source_token.owner`.
4. **CPI a `identity-verifier`:** Ejecutar `identity_verifier::cpi::verify_proof` en lugar de deserializar manualmente.
5. **Eliminación de Oráculos Pesados:** Remover las validaciones de Precio (Pyth) y Reservas del hook. Estas deben ser validadas off-chain o en un paso previo, no en el hook de transferencia, para respetar el límite de CU.

### Criterios de Aceptación
- [ ] El programa compila sin errores de `ZeroCopy` o deserialización.
- [ ] Una prueba de integración que intente pasar una cuenta `merkle_root` falsa (con owner incorrecto) falla inmediatamente con `ConstraintOwner` de Anchor, **antes** de ejecutar cualquier lógica.
- [ ] El hook permite transferencias con proof válida y las rechaza con `ErrorCode::KycNotVerified` o `ProofSenderMismatch` si la proof es inválida o no coincide con el sender.
- [ ] El consumo total de CU del hook (incluyendo la CPI) es **< 50,000 CU**.

### ⚠️ Plan de Contingencia (Alternativas)
- **Si la CPI a `identity-verifier` introduce complejidad o límites de stack:** Inlining. Copiar la función `utils::compute_merkle_root` directamente dentro del archivo `lib.rs` del `compliance-hook`. Esto elimina la necesidad de la CPI, reduce el consumo de CU y mantiene la seguridad siempre que se mantenga la validación estricta `owner = identity_verifier::ID` en el contexto.

---

## Fase 4: Integración Frontend y Pruebas E2E
**Objetivo:** Alinear la interfaz de usuario con la nueva arquitectura, eliminando flujos obsoletos y habilitando la inyección de pruebas Merkle.

### Tópicos de Implementación
1. **Limpieza de UI:** Eliminar rutas y componentes de `deploy` (token custom) y `register-identity` (formularios de PII).
2. **Flujo "Vincular Identidad":** El usuario conecta su wallet Solana. El frontend consulta una API (o usa el SDK de Cosmos) para obtener la `MerkleProof` de esa dirección.
3. **Inyección en Transferencia:** Modificar el componente de transferencia para usar `@solana/spl-token`. Al crear la `createTransferCheckedInstruction`, serializar la `MerkleProof` (leaf + index + proof) y adjuntarla al array `extraAccounts` o al campo de datos del hook según la especificación de Token-2022.
4. **Manejo de Errores UI:** Mostrar mensajes claros ("Compliance Check Failed: Identidad no verificada") cuando el hook rechace la transacción.

### Criterios de Aceptación
- [ ] `pnpm build` del frontend Next.js completa sin errores de TypeScript.
- [ ] Flujo E2E exitoso: Usuario con identidad en Cosmos → Obtiene Proof → Transfiere RWA en Solana exitosamente.
- [ ] Flujo E2E de fallo controlado: Usuario sin identidad intenta transferir → La transacción es rechazada por el hook y la UI muestra el error correcto.
- [ ] Cero formularios que soliciten nombre, documento o datos personales en el frontend.

### ⚠️ Plan de Contingencia (Alternativas)
- **Si la generación de pruebas en el frontend es demasiado lenta o compleja:** Implementar un "Modo Desarrollador" o un endpoint de backend temporal que, dada una dirección de wallet, devuelva la prueba Merkle pre-calculada para facilitar las pruebas E2E hasta que la integración con la API de Cosmos esté totalmente estable.

---

## Fase 5: Hardening de Seguridad y Preparación para Auditoría
**Objetivo:** Elevar la calidad del código a nivel de auditoría externa institucional.

### Tópicos de Implementación
1. **Fuzzing con Trident:** Escribir harnesses para `verify_proof` (inyectando proofs de longitud variable o datos corruptos) y `transfer_hook` (inyectando `transfer_hook_data` malformado).
2. **Auditoría Estática:** Integrar `cargo audit` y `cargo deny` en el pipeline de GitHub Actions.
3. **Gestión de Autoridades:** Crear un script de despliegue (`scripts/transfer-authorities.ts`) que, inmediatamente después del despliegue, transfiera `mint_authority` y `freeze_authority` a una cuenta Multisig (ej. Squads V4).
4. **Documentación:** Actualizar ADRs y crear un `SECURITY.md` con el Threat Model actualizado.

### Criterios de Aceptación
- [ ] 0 vulnerabilidades críticas o altas reportadas por `cargo audit`.
- [ ] El fuzzing se ejecuta durante 1 hora sin encontrar pánicos (panics) ni abortos.
- [ ] El script de transferencia de autoridades se ejecuta exitosamente en el entorno de staging.
- [ ] Cobertura de pruebas (test coverage) > 85% en los tres programas principales.

### ⚠️ Plan de Contingencia (Alternativas)
- **Si el fuzzing revela pánicos por desbordamiento (out-of-bounds):** Implementar validaciones `require!(proof.len() <= MAX_PROOF_DEPTH, ErrorCode::ProofTooLong)` y `require!(transfer_hook_data.len() >= MIN_REQUIRED_LENGTH, ErrorCode::InvalidData)` de forma defensiva en todos los puntos de entrada de datos externos.
- **Si la auditoría externa solicita cambios mayores:** Activar la instrucción `emergency_pause` en el `compliance-hook` para detener todas las transferencias mientras se implementa y despliega el parche vía migración de programa.

---

## 7. Matriz de Riesgos y Planes de Contingencia Globales

| Riesgo Identificado | Probabilidad | Impacto | Señal de Alerta | Plan de Contingencia (Alternativa) |
| :--- | :---: | :---: | :--- | :--- |
| **Conflicto de Dependencias Rust** | Alta | Alto (Bloqueo) | Error `E0283` o `wasm-bindgen`. | Usar Docker con imagen `solanalabs/solana:v1.18.26` para aislar el entorno. |
| **Exceso de Compute Units (CU)** | Media | Alto (DoS) | Transacciones fallan con "Compute unit limit exceeded". | 1) Reducir `MAX_PROOF_DEPTH` a 16. 2) Inlining de la función Merkle en el hook para evitar CPI. |
| **Vulnerabilidad de Sustitución** | Media | Crítico | El hook acepta una cuenta `merkle_root` falsa. | Validación estricta `owner = identity_verifier::ID` en el macro `#[account]` de Anchor. |
| **Fallo en Integración Cosmos** | Media | Medio | El frontend no puede obtener la proof a tiempo. | Permitir entrada manual de la proof (string base64/hex) en la UI como fallback temporal. |
| **Pérdida de Autoridad del Mint** | Baja | Crítico | Clave privada del deployer comprometida. | Transferencia inmediata a Multisig (Squads) como primer paso post-despliegue. |

---

## 🎯 Próximos Pasos Inmediatos (Día 1)

1. **Ejecutar Fase 0:** Aplicar las correcciones de `Cargo.toml` y `rustup default 1.79.0` proporcionadas en la respuesta anterior.
2. **Validar Compilación:** Confirmar que `cargo build --workspace` pasa limpiamente.
3. **Iniciar Fase 3 (Prioridad Máxima):** Aplicar el código correctivo del `compliance-hook` (eliminación de `try_from_slice` e implementación de la CPI segura) para cerrar la vulnerabilidad crítica identificada.
