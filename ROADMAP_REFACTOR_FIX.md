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


A continuación, presento los **Roadmaps Exhaustivamente Detallados** para cada proyecto por separado. Cada roadmap define el alcance, las funcionalidades nativas, las interacciones cross-chain, el estado actual y fases con criterios de aceptación estrictos. 

---

# 🌌 ROADMAP 1: AEGIS COSMOS (CosmWasm / Cosmos SDK)

## 🎯 Alcance y Definición de Funcionalidades
**Propósito**: Capa de ejecución de RWA, verificación criptográfica ZK, gobernanza DAO y privacidad de datos (PII) en el ecosistema Cosmos/Secret Network.

### 🔹 Funciones NATIVAS del Proyecto (Cosmos)
1. **aegis-rwa (CW20)**: Emisión, transferencia y quema de tokens RWA con metadatos y roles de admin/compliance.
2. **aegis-zk-verifier**: Verificación local de pruebas Groth16 (BN254) para KYC, edad, jurisdicción y sanciones.
3. **aegis-governance**: Sistema de propuestas, votación ponderada por snapshots, quórum, timelock y veto.
4. **identity-registry & credential-issuer**: Registro descentralizado de DIDs y emisión/revocación de Credenciales Verificables (W3C VC).
5. **merkle-anchor & aegis-nullifier**: Gestión de raíces de Merkle para pruebas de inclusión y prevención de doble gasto (replay attacks).
6. **aegis-pii-vault**: Almacenamiento y políticas de desencriptación de datos sensibles (diseñado para migrar a Secret Network).

### 🔹 Funciones de INTERACCIÓN con `aegis-rwa` (Solana)
1. **Recepción IBC (UpdateRoot)**: Recibir paquetes IBC desde Solana con nuevas raíces de Merkle de identidades aprobadas para actualizar el `merkle-anchor` local.
2. **Solicitud IBC (ComplianceQuery)**: Enviar paquetes IBC a Solana para consultar el estado OFAC/sanciones en tiempo real si el oráculo local de Cosmos está desactualizado.
3. **Sincronización de Estado**: Rollback atómico de paquetes IBC en caso de timeout para mantener la consistencia del estado de identidad entre cadenas.

---

## 📊 Estado Actual
- **Fortalezas**: Documentación arquitectónica sólida (8 ADRs), estructura de carpetas clara, compilación exitosa de módulos base (identity, credential, merkle) con tests unitarios pasando.
- **Debilidades Críticas**: 
  - Uso de aritmética de punto flotante (`f64`) en `aegis-governance` (riesgo de no determinismo).
  - Conversión insegura de bytes a campo Fr en `aegis-zk-verifier` (`new_unchecked`).
  - Falta de snapshot de balances en gobernanza (vulnerable a flash loans).
  - `aegis-pii-vault` es un placeholder sin verificación real de atestación TEE.

---

## 🗺️ Fases del Roadmap (8 Semanas)

### **Fase 1: Correcciones Críticas de Seguridad y Lógica (Semanas 1-2)**
**Objetivo**: Eliminar vulnerabilidades matemáticas y de lógica que comprometen la integridad del protocolo.
- **Tareas Nativas**:
  1. Reemplazar toda la lógica de `f64` en `check_proposal_status` por aritmética entera: `yes_votes * 100 >= total_votes * threshold_percent`.
  2. Corregir `bytes_to_fr` en `aegis-zk-verifier` para usar `Fr::from_be_bytes_mod_order` o validar explícitamente el límite del campo BN254.
  3. Implementar un mecanismo de `Snapshot` en `aegis-governance` que congele los `MEMBER_WEIGHTS` en el bloque de creación de la propuesta.
  4. Corregir la lógica de `is_registered` en los contratos de identidad para que valide pruebas, no que compare hojas con raíces.
- **Criterios de Aceptación**:
  - [ ] `cargo clippy --workspace -- -D warnings` pasa sin errores.
  - [ ] 100% de los tests unitarios pasan, incluyendo nuevos tests de borde para aritmética entera y límites de campo Fr.
  - [ ] Auditoría estática (Slither/Cargo-audit) no reporta vulnerabilidades de alta severidad.

### **Fase 2: Hardening de Privacidad y Compliance (Semanas 3-4)**
**Objetivo**: Transformar los placeholders de privacidad y compliance en implementaciones robustas.
- **Tareas Nativas**:
  1. Migrar `aegis-pii-vault` a un contrato compatible con **SNIP-21** (Secret Network) o implementar un módulo de verificación de atestación remota (Remote Attestation) que valide firmas ECDSA del enclave antes de permitir cualquier desencriptación.
  2. Implementar la lógica real de `revoke_credential` en `credential-issuer` que actualice inmediatamente el `revocation-registry` y emita eventos indexables.
  3. Endurecer el fallback de claves en `aegis-zk-verifier`: eliminar el fallback a `default_verification_key` o requerir una firma multisig del DAO para cambiarla.
- **Criterios de Aceptación**:
  - [ ] El contrato PII Vault rechaza cualquier intento de desencriptación sin una firma de atestación válida (mockeada en tests, pero con la estructura criptográfica correcta).
  - [ ] Las credenciales revocadas fallan inmediatamente en cualquier flujo de verificación ZK posterior.

### **Fase 3: Integración y Robustez IBC (Semanas 5-6)**
**Objetivo**: Garantizar la comunicación cross-chain con `aegis-rwa` de forma atómica y segura.
- **Tareas de Interacción**:
  1. Implementar y probar `ibc_packet_receive` en `aegis-zk-verifier` / `merkle-anchor` para procesar paquetes `UpdateRoot` provenientes de Solana.
  2. Implementar `ibc_packet_ack` y `ibc_packet_timeout` con lógica de **rollback de estado** (eliminar entradas de `PENDING_VERIFICATIONS` y registrar el fallo en `VERIFICATION_RESULTS`).
  3. Definir el esquema de datos Protobuf para los paquetes IBC (ej. `MerkleRootUpdatePacket`, `ComplianceQueryPacket`).
- **Criterios de Aceptación**:
  - [ ] Tests de integración E2E usando `hermes` o `ibc-test-framework` que simulen: envío desde Solana -> recepción en Cosmos -> actualización de estado -> ACK exitoso.
  - [ ] Test de timeout que verifique que el estado pendiente se limpia correctamente sin corromper el contrato.

### **Fase 4: Preparación para Auditoría Externa y Mainnet (Semanas 7-8)**
**Objetivo**: Estabilización final, observabilidad y entrega a auditores.
- **Tareas Nativas**:
  1. Instrumentación de métricas Prometheus (ej. `zk_verification_duration`, `governance_proposal_count`, `ibc_timeout_total`).
  2. Generación de scripts de despliegue deterministas (usando `tx` o `wasmd`) con direcciones predecibles.
  3. Elaboración del dossier de auditoría (Threat Model actualizado, especificación de estados, invariantes).
- **Criterios de Aceptación**:
  - [ ] Dashboard de Grafana funcional con las métricas definidas en un entorno de testnet local.
  - [ ] Dossier de auditoría revisado y aprobado por el equipo de seguridad interno.
  - [ ] Despliegue exitoso en una testnet pública (ej. Sei, Osmosis o Secret Network) con todos los contratos interactuando.

---

# 🌞 ROADMAP 2: AEGIS RWA (Solana / Anchor)

## 🎯 Alcance y Definición de Funcionalidades
**Propósito**: Capa de liquidación y cumplimiento normativo en Solana, utilizando Token-2022, Transfer Hooks, Oráculos de precios/reservas y verificación de identidad basada en Merkle.

### 🔹 Funciones NATIVAS del Proyecto (Solana)
1. **solana-rwa (Core)**: Gestión de balances, supply, congelamiento de cuentas y roles de agentes autorizados.
2. **compliance-hook-refactor**: Transfer Hook de Token-2022 que intercepta transferencias para validar KYC, OFAC y límites.
3. **identity-verifier**: Almacenamiento y actualización de la raíz de Merkle de identidades aprobadas, y verificación de pruebas de inclusión (Merkle Proof).
4. **compliance-oracle & reserve-oracle**: Validación de listas de sanciones (OFAC) y atestación de reservas (Proof of Reserves).
5. **pyth-mock**: Integración con feeds de precios de Pyth para validación de umbrales de valor.

### 🔹 Funciones de INTERACCIÓN con `aegis_cosmos`
1. **Envío IBC (UpdateRoot)**: Un relayer monitorea el registro de identidades en Cosmos y, ante un cambio, envía un paquete IBC a Solana para actualizar el `merkle_root` en `identity-verifier`.
2. **Respuesta IBC (ComplianceQuery)**: Recibir consultas de Cosmos sobre el estado de una wallet específica y responder con un paquete ACK que contenga el resultado de la verificación OFAC local.

---

## 📊 Estado Actual
- **Fortalezas**: 4 programas compilan limpiamente (`compliance-aggregator`, `compliance-oracle`, `pyth-mock`, `reserve-oracle`). Buena estructura de eventos y logging.
- **Debilidades Críticas**: 
  - **Bloqueo de Compilación (50%)**: Errores E0283 (`spl-token-2022`) y E0432 (`anchor-lang`) con Rust nightly.
  - **Placeholders Peligrosos**: `compliance-hook-refactor` tiene `let is_valid = true;` para OFAC y solo verifica `data_len() > 0` para KYC.
  - **Lógica Rota**: `is_registered` en `identity-verifier` compara la wallet directamente con la raíz de Merkle, lo cual es matemáticamente incorrecto.

---

## 🗺️ Fases del Roadmap (8 Semanas)

### **Fase 1: Estabilización del Build y Toolchain (Semanas 1-2)**
**Objetivo**: Lograr que el 100% del workspace de Rust compile sin errores ni warnings críticos.
- **Tareas Nativas**:
  1. Revertir el uso de `rustc nightly-2026-12-26`. Volver a una versión estable soportada por Solana (ej. `1.81.0` o la recomendada por la documentación actual de Solana/Anchor).
  2. Actualizar o hacer pinning de versiones en `Cargo.toml`: usar una versión estable de `anchor-lang` (ej. `0.30.1` o migrar a `1.0.0-rc` si el ecosistema lo permite) y `spl-token-2022` compatible.
  3. Eliminar los stubs de `main.rs` innecesarios y resolver los conflictos de namespaces (E0432) y traits (E0283).
- **Criterios de Aceptación**:
  - [ ] `cargo build --workspace --release` ejecuta exitosamente para los 8 programas.
  - [ ] `cargo clippy --workspace -- -D warnings` pasa sin errores.
  - [ ] El CI/CD de GitHub Actions ejecuta el build en verde.

### **Fase 2: Eliminación de Placeholders y Corrección de Lógica (Semanas 3-4)**
**Objetivo**: Reemplazar la lógica simulada por validaciones criptográficas y de estado reales.
- **Tareas Nativas**:
  1. **Corregir `identity-verifier`**: Reescribir `is_registered` y `verify_proof` para que acepten un `Vec<[u8; 32]>` (la prueba), la `leaf` (wallet) y el `index`, reconstruyendo la raíz y comparándola con la almacenada.
  2. **Endurecer `compliance-hook-refactor`**: 
     - Eliminar `let is_valid = true;`. Implementar una llamada CPI real a `compliance-oracle` para verificar la wallet contra la lista de sanciones.
     - Reemplazar la validación `data_len() > 0` por una validación de que la cuenta de identidad pertenece al programa `identity-verifier` Y contiene un flag de `is_verified == true` en su estado deserializado.
  3. Implementar checks de límites de transferencia (transfer limits) configurables por token en el hook.
- **Criterios de Aceptación**:
  - [ ] Tests unitarios que demuestren que una transferencia es rechazada si la wallet está en la lista OFAC (mockeada).
  - [ ] Tests unitarios que demuestren que una prueba de Merkle inválida o para una wallet no registrada bloquea la transferencia.
  - [ ] Cero variables o flags hardcodeados a `true` en flujos de validación.

### **Fase 3: Integración Token-2022 y Oráculos (Semanas 5-6)**
**Objetivo**: Vincular los programas de compliance con el token real y los feeds de datos externos.
- **Tareas Nativas**:
  1. Configurar la extensión `TransferHook` en el programa `solana-rwa` para que apunte correctamente a la dirección del programa `compliance-hook-refactor`.
  2. Implementar la lectura de datos de Pyth en `compliance-aggregator` para validar que el valor de la transferencia no exceda los umbrales permitidos sin una verificación de nivel superior.
  3. Implementar la lógica de `reserve-oracle` para que valide que el supply total del token no exceda las reservas atestadas.
- **Criterios de Aceptación**:
  - [ ] Test de integración en `solana-rwa` que emita un token, configure el hook, y realice una transferencia exitosa y una fallida (por monto o por identidad).
  - [ ] Los programas de oráculo devuelven errores claros si los datos de Pyth o las reservas están desactualizados (stale data check).

### **Fase 4: Integración IBC y Auditoría Externa (Semanas 7-8)**
**Objetivo**: Conectar con Cosmos y preparar el código para una auditoría de seguridad profesional.
- **Tareas de Interacción**:
  1. Implementar un relayer (o usar Wormhole/IBC bridge compatible con Solana) que escuche eventos `MerkleRootUpdated` en Cosmos y envíe una transacción a Solana llamando a `identity-verifier::update_root`.
  2. Implementar el manejo de paquetes IBC entrantes en Solana (si se usa un puente IBC nativo) para actualizar el estado de identidad de forma trust-minimized.
  3. Generar el informe de cobertura de tests (`cargo tarpaulin` o similar) y documentar todas las invariantes de los programas Anchor.
- **Criterios de Aceptación**:
  - [ ] Demostración E2E: Se registra una identidad en Cosmos -> El relayer actualiza la raíz en Solana -> Un usuario con esa identidad puede transferir tokens RWA en Solana.
  - [ ] Cobertura de tests superior al 85% en todos los programas críticos (`compliance-hook`, `identity-verifier`, `solana-rwa`).
  - [ ] Dossier de auditoría entregado, incluyendo el árbol de decisiones de seguridad y los vectores de ataque mitigados.

---

# 🔗 MATRIZ DE INTERACCIÓN CROSS-CHAIN (Resumen)

| Dirección | Trigger / Evento | Protocolo / Mecanismo | Datos Transmitidos | Acción en el Proyecto Destino |
| :--- | :--- | :--- | :--- | :--- |
| **Cosmos ➔ Solana** | Nueva identidad registrada o revocada en `identity-registry` / `merkle-anchor`. | IBC (v3) o Puente de Mensajería (ej. Wormhole). | `new_root` ([u8; 32]), `timestamp`, firma del relayer autorizado. | `identity-verifier::update_root`: Valida la firma del relayer, verifica el intervalo de tiempo mínimo y actualiza la raíz de Merkle en Solana. |
| **Solana ➔ Cosmos** | Consulta de estado de compliance (ej. "¿Está esta wallet sancionada?") desde un contrato Cosmos. | IBC Packet (Query/Response). | `wallet_address` ([u8; 32]), `query_id`. | `compliance-oracle` procesa la consulta localmente y envía un `ibc_packet_ack` con el resultado (`is_sanctioned: bool`). |
| **Solana ➔ Cosmos** | Fallo de timeout en una consulta de compliance. | IBC Timeout Handler. | `query_id`, `reason`. | `aegis-zk-verifier` en Cosmos elimina la entrada de `PENDING_VERIFICATIONS` y registra el fallo, permitiendo reintentos o fallback a reglas locales. |

---

### 📌 Notas Finales para la Ejecución
1. **Prioridad Absoluta**: La **Fase 1 de ambos proyectos** es bloqueante. No tiene sentido avanzar en la integración IBC (Fase 3/4) si el hook de Solana acepta transferencias de wallets sancionadas (placeholder) o si la gobernanza de Cosmos puede ser manipulada por aritmética `f64`.
2. **Gestión de Dependencias**: En `aegis-rwa`, la decisión de usar Rust Nightly fue un error arquitectónico que causó los bloqueos actuales. Se debe establecer una política estricta de usar solo versiones **Stable** de Rust aprobadas por el ecosistema Solana/Anchor.
3. **Verificación Independiente**: Se recomienda encarecidamente que, tras completar la Fase 4, se contrate una auditoría externa (ej. OtterSec para Solana, Oak Security para Cosmos) antes de cualquier despliegue en Mainnet, dada la naturaleza financiera y regulatoria (RWA/KYC) de estos contratos.
