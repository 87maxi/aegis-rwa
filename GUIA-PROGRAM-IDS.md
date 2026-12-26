# 🔒 Guía: Cómo Mantener Program IDs Constantes Durante el Desarrollo

## 📋 Resumen

En Solana/Anchor, cuando ejecutas `anchor deploy`, **los smart contracts se despliegan en NUEVAS direcciones** cada vez. Esto es el comportamiento por defecto y seguro para producción.

Sin embargo, para **desarrollo**, puedes y debes mantener IDs constantes para:
- No romper tu frontend/UI
- Evitar reconfiguración constante
- Testing consistente

---

## ✅ SOLUCIÓN IMPLEMENTADA

El proyecto AEGIS RWA ahora tiene una solución completa para mantener IDs constantes:

### 1. Anchor.toml - Source of Truth

```toml
[programs.localnet]
compliance_aggregator = "FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
compliance_hook = "6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS"
compliance_oracle = "2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa"
identity_registry = "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
pyth_mock = "5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU"
reserve_oracle = "66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc"
solana_rwa = "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
```

**Estos IDs SON EL DESPLIEGUE ACTUAL** - una vez configurados, NO CAMBIAN.

### 2. Todas las Configuraciones Sincronizadas

| Archivo | Estado |
|---------|--------|
| `solana-rwa/Anchor.toml` | ✅ Sincronizado |
| `solana-rwa/rwa.config.yaml` | ✅ Sincronizado |
| `solana-rwa/.env.example` | ✅ Sincronizado |
| `web/.env.example` | ✅ Sincronizado |
| `web/src/config/solana.ts` | ✅ Sincronizado |

---

## 🛡️ Cómo Mantener IDs Constantes

### Opción 1: NO Redeploy (RECOMENDADO para desarrollo)

Si estás desarrollando y NO necesitas cambiar el código del smart contract:

```bash
# ✅ Solo compila - NO cambia las IDs
cd solana-rwa
cargo build-bpf
```

**Resultado**: Los programas se compilan pero NO se despliegan en nuevas direcciones.

### Opción 2: Anchor Deploy con Misma Keypair

Si necesitas redeploy (cambiaste el código), usa LA MISMA keypair:

```bash
cd solana-rwa
anchor deploy --provider.cluster localnet
```

La keypair `~/.config/solana/id.json` genera direcciones **determinísticas** para el mismo código.

⚠️ **PERO**: Si cambias el código del contract, Anchor genera NUEVAS direcciones incluso con misma keypair.

### Opción 3: Pinned Program Addresses (Solana CLI)

Para deployment controlado:

```bash
# 1. Crea una keypair para el programa
solana-keygen new --outfile program-keypair.json

# 2. Deploy usando address específica
solana program deploy --program-id program-keypair.json ./target/deploy/program.so
```

**Ventaja**: Si no cambias el bytecode, usa MISMA dirección.

### Opción 4: Anchor.toml + Skip-Deploy

Para desarrollo rápido, evita redeploy:

```bash
# Solo build sin deploy
cargo build-bpf --bpf-program solana_rwa ./target/deploy/solana_rwa.so
```

---

## 🔧 Script de Validación

El proyecto incluye `scripts/validate-program-ids.sh`:

```bash
# Verifica consistencia de IDs
./scripts/validate-program-ids.sh

# Salida: ✅ TODOS LOS PROGRAM IDs SON CONSISTENTES
# Si hay problemas: ❌ INCONSISTENCIAS DETECTADAS
```

---

## 📝 Flujo de Trabajo Recomendado

### Día a Día (Desarrollo)

```bash
# 1. Solo compila (no despliega)
cargo build-bpf

# 2. Ejecuta tests
yarn test

# 3. Frontend funciona con las mismas IDs siempre
npm run dev
```

### Cuando Cambias el Smart Contract

```bash
# 1. Haz cambios en el contrato
# 2. Compila
cargo build-bpf

# 3. ¡IMPORTANTE! - Verifica los IDs
./scripts/validate-program-ids.sh

# 4. Si ID cambió, actualiza TODO (o haz redeploy con same key)
```

---

## ⚠️ Advertencias Importantes

### ❌ Lo que NO hacer

```bash
# NO hagas esto durante desarrollo regular:
anchor deploy  # → Genera nuevas IDs cada vez

# NO commitees .env.local con IDs diferentes
# → Rompe la consistencia entre desarrolladores
```

### ✅ Lo que SÍ hacer

```bash
# ✅ Usa cargo build-bpf (solo compila)
cargo build-bpf

# ✅ Valida IDs antes de desplegar
./scripts/validate-program-ids.sh

# ✅ Mantén un .env.local con las CORRECTAS IDs
# (copiado una vez de .env.example)
```

---

## 🔍 ¿Por qué mis IDs cambian?

### Causa #1: Anchor Deploy cada vez
```bash
# Anchor genera nuevas direcciones para cada deploy
anchor deploy  # → ¡NUEVAS IDS!
```

### Causa #2: Keypair diferente
```bash
# Cada keypair genera direcciones diferentes
anchor deploy --wallet other-key.json  # → ¡NUEVAS IDS!
```

### Causa #3: Código del contract cambia
```rust
// Si modificas el contract
pub fn new_function() {}  // → ¡Bytecode diferente → NUEVAS IDS!
```

### Causa #4: Config files desincronizados
```bash
# Anchor.toml dice ID A
# web/.env.example dice ID B  
# → Tu frontend usa B, pero on-chain está A → ERROR
```

---

## 🎯 Solución Completa Implementada

### 1. Source de Verdad Único

**Anchor.toml** es AHORA la fuente de verdad:
- Todos los IDs en otros archivos coinciden
- Script de validación verifica automáticamente

### 2. Documentación Clara

Cada archivo de configuración tiene comentarios:
- `web/src/config/solana.ts`: "FIXED LOCALNET IDs - Permanent"
- `Anchor.toml`: "PERSISTENT PROGRAM IDs - DEVELOPMENT SAFETY"

### 3. Validación Automática

```bash
./scripts/validate-program-ids.sh
# ✅ Verifica todos los archivos automáticamente
```

---

## 📊 Checklist de Consistencia

Antes de commiter cambios:

- [ ] `Anchor.toml` tiene los IDs correctos
- [ ] `rwa.config.yaml` sincronizado con Anchor.toml
- [ ] `web/.env.example` sincronizado
- [ ] `web/src/config/solana.ts` DEFAULT_PROGRAM_IDS actualizado
- [ ] `solana-rwa/.env.example` sincronizado
- [ ] `./scripts/validate-program-ids.sh` pasa ✅

---

## 🚨 ¿Qué pasa si mis IDs cambian?

### Paso 1: Identificar cambios
```bash
./scripts/validate-program-ids.sh
# Te mostrará qué IDs cambiaron
```

### Paso 2: Actualizar todo
```bash
# Actualiza TODO en un solo lugar
# Ejemplo - web/src/config/solana.ts:
const DEFAULT_PROGRAM_IDS = {
  solanaRwa: 'NUEVO_ID_DE_ANCHOR',  // ← Cambiar solo aquí
  identityRegistry: 'NUEVO_ID',
  # ... todos los demás
}
```

### Paso 3: Verificar
```bash
./scripts/validate-program-ids.sh
# Debe decir ✅ TODOS CONSISTENTES
```

### Paso 4: Crear .env.local si es necesario
```bash
cp web/.env.example web/.env.local
# Actualizar con las NUEVAS IDs
```

---

## 🎓 Buenas Prácticas

### Para Desarrollo Local

1. **Deploy una vez** - No redeploy a menos que cambies contrato
2. **Misma keypair** - Usa `~/.config/solana/id.json` siempre
3. **Validar antes de commitear** - Usa el script de validación
4. **Documentar cambios** - Si cambias IDs, explica por qué

### Para Producción

1. **Deploy en mainnet** - Generará IDs únicas
2. **Registrar IDs** - Anótalos en documentación
3. **No cambiar** - Una vez en producción, no redeploy a menos que sea necesario
4. **Versionar** - Nuevas IDs = nueva versión del contrato

---

## 📞 Soporte

Si tus IDs cambian y no entiende por qué:

1. Ejecuta `./scripts/validate-program-ids.sh`
2. Revisa qué IDs cambiaron
3. Verifica si ejecutaste `anchor deploy`
4. Verifica si tu keypair es el mismo
5. Revisa si cambiaste el código del contract

**Recuerda**: En desarrollo, NO necesitas redeploy frecuentemente. Solo build-bpf.

---

**Estado**: ✅ Solución completa implementada  
**Fecha**: 2026-12-26  
**Versión**: 2.1.0
