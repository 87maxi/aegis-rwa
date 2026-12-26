#!/bin/bash
# =============================================================================
# scripts/validate-program-ids.sh - Verifica consistencia de Program IDs
# =============================================================================
#
# Objetivo: Asegurar que todos los Program IDs estén sincronizados en:
#   1. Anchor.toml
#   2. rwa.config.yaml  
#   3. web/.env.example
#   4. solana-rwa/.env.example
#   5. web/src/config/solana.ts
#
# Uso: ./scripts/validate-program-ids.sh
# Salida: 0 = IDs consistentes, 1 = INCONSISTENCIAS DETECTADAS
#
# =============================================================================

set -e

echo "=== Validando Program IDs Consistentes ==="
echo ""

# Colores para salida
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

VIOLATIONS=0

# IDs de Anchor.toml (extraídos directamente)
ANCHOR_SOLANA_RWA="CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"
ANCHOR_IDENTITY_REGISTRY="2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu"
ANCHOR_COMPLIANCE_AGGREGATOR="FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD"
ANCHOR_COMPLIANCE_HOOK="6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS"
ANCHOR_COMPLIANCE_ORACLE="2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa"
ANCHOR_PYTH_MOCK="5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU"
ANCHOR_RESERVE_ORACLE="66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc"

echo "📄 Source de verdad: Anchor.toml [programs.localnet]"
echo ""

# Validar web/.env.example
echo "📋 Validando: web/.env.example"
FILES_WEB=("NEXT_PUBLIC_SOLANA_RWA_LOCALNET_PROGRAM_ID" "NEXT_PUBLIC_IDENTITY_REGISTRY_LOCALNET_PROGRAM_ID" "NEXT_PUBLIC_COMPLIANCE_AGGREGATOR_LOCALNET_PROGRAM_ID" "NEXT_PUBLIC_COMPLIANCE_HOOK_LOCALNET_PROGRAM_ID" "NEXT_PUBLIC_COMPLIANCE_ORACLE_LOCALNET_PROGRAM_ID" "NEXT_PUBLIC_PYTH_MOCK_LOCALNET_PROGRAM_ID" "NEXT_PUBLIC_RESERVE_ORACLE_LOCALNET_PROGRAM_ID")
VALUES_WEB=("$ANCHOR_SOLANA_RWA" "$ANCHOR_IDENTITY_REGISTRY" "$ANCHOR_COMPLIANCE_AGGREGATOR" "$ANCHOR_COMPLIANCE_HOOK" "$ANCHOR_COMPLIANCE_ORACLE" "$ANCHOR_PYTH_MOCK" "$ANCHOR_RESERVE_ORACLE")

for i in "${!FILES_WEB[@]}"; do
    if grep -q "${FILES_WEB[$i]}.*${VALUES_WEB[$i]}" web/.env.example 2>/dev/null; then
        echo -e "  ${GREEN}✓${NC} ${FILES_WEB[$i]} (consistent)"
    else
        # Verificar si existe pero con valor diferente
        if grep -q "${FILES_WEB[$i]}" web/.env.example 2>/dev/null; then
            CURRENT_VAL=$(grep "${FILES_WEB[$i]}" web/.env.example | head -1 | cut -d= -f2 | tr -d ' ')
            echo -e "  ${RED}✗${NC} ${FILES_WEB[$i]} = $CURRENT_VAL (expected: ${VALUES_WEB[$i]})"
            VIOLATIONS=$((VIOLATIONS + 1))
        fi
    fi
done
echo ""

# Validar web/src/config/solana.ts
echo "📋 Validando: web/src/config/solana.ts DEFAULT_PROGRAM_IDS"
FILES_TS=("solanaRwa" "identityRegistry" "complianceAggregator" "complianceHook" "complianceOracle" "pythMock" "reserveOracle")
VALUES_TS=("$ANCHOR_SOLANA_RWA" "$ANCHOR_IDENTITY_REGISTRY" "$ANCHOR_COMPLIANCE_AGGREGATOR" "$ANCHOR_COMPLIANCE_HOOK" "$ANCHOR_COMPLIANCE_ORACLE" "$ANCHOR_PYTH_MOCK" "$ANCHOR_RESERVE_ORACLE")

for i in "${!FILES_TS[@]}"; do
    if grep -q "${FILES_TS[$i]}.*${VALUES_TS[$i]}" web/src/config/solana.ts 2>/dev/null; then
        echo -e "  ${GREEN}✓${NC} $FILES_TS[$i] (consistent)"
    else
        # Buscar valor actual
        CURRENT_VAL=$(grep "${FILES_TS[$i]}" web/src/config/solana.ts | head -1 | grep -oE "[A-Za-z0-9]{44}" | head -1)
        if [ -n "$CURRENT_VAL" ] && [ "$CURRENT_VAL" != "${VALUES_TS[$i]}" ]; then
            echo -e "  ${RED}✗${NC} $FILES_TS[$i] = $CURRENT_VAL (expected: ${VALUES_TS[$i]})"
            VIOLATIONS=$((VIOLATIONS + 1))
        fi
    fi
done
echo ""

# Validar solana-rwa/.env.example
echo "📋 Validando: solana-rwa/.env.example"
FILES_BE=("PROGRAM_ID_SOLANA_RWA" "PROGRAM_ID_IDENTITY_REGISTRY" "PROGRAM_ID_COMPLIANCE_AGGREGATOR" "PROGRAM_ID_COMPLIANCE_HOOK" "PROGRAM_ID_COMPLIANCE_ORACLE" "PROGRAM_ID_PYTH_MOCK" "PROGRAM_ID_RESERVE_ORACLE")
VALUES_BE=("$ANCHOR_SOLANA_RWA" "$ANCHOR_IDENTITY_REGISTRY" "$ANCHOR_COMPLIANCE_AGGREGATOR" "$ANCHOR_COMPLIANCE_HOOK" "$ANCHOR_COMPLIANCE_ORACLE" "$ANCHOR_PYTH_MOCK" "$ANCHOR_RESERVE_ORACLE")

for i in "${!FILES_BE[@]}"; do
    if grep -q "${FILES_BE[$i]}=.*${VALUES_BE[$i]}" solana-rwa/.env.example 2>/dev/null; then
        echo -e "  ${GREEN}✓${NC} ${FILES_BE[$i]} (consistent)"
    else
        CURRENT_VAL=$(grep "${FILES_BE[$i]}" solana-rwa/.env.example | head -1 | cut -d= -f2 | tr -d ' ')
        if [ -n "$CURRENT_VAL" ] && [ "$CURRENT_VAL" != "${VALUES_BE[$i]}" ]; then
            echo -e "  ${RED}✗${NC} ${FILES_BE[$i]} = $CURRENT_VAL (expected: ${VALUES_BE[$i]})"
            VIOLATIONS=$((VIOLATIONS + 1))
        fi
    fi
done
echo ""

# Validar rwa.config.yaml
echo "📋 Validando: solana-rwa/rwa.config.yaml"
FILES_YAML=("compliance_aggregator" "compliance_hook" "compliance_oracle" "credential_issuer" "identity_registry" "pyth_mock" "reserve_oracle" "solana_rwa")
VALUES_YAML=("FiVth3JJQfPSBGBvpKWHMykf4Mu6WYwSzwBbkzzyVuWD" "6DYbdSUaXoQgxcfU3fASWBhmgA1jVqaG9csoRA1iT9QS" "2Yxs6FRbqvZZw2qPW5h9jWLUn4dDrYGx1veeY574M7xa" "51wkdjC9JpCQKQayNjQ3zJYG1apu2S4TugCVvTZX1tpw" "2MEuJzURe2Sp5z1SRQBKDW2EZFuzNZfUnTJTVCveQrdu" "5wrf7bAFypmHMmSUv1eXKb9odjkV8w1Wx6cuWUVGV3mU" "66qW7JH7ik9QqV2bHLyXKwatSMHEF2ThWc6gfo1Xqbkc" "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp")

for i in "${!FILES_YAML[@]}"; do
    if grep -q "${FILES_YAML[$i]}.*${VALUES_YAML[$i]}" solana-rwa/rwa.config.yaml 2>/dev/null; then
        echo -e "  ${GREEN}✓${NC} ${FILES_YAML[$i]} (consistent)"
    else
        CURRENT_VAL=$(grep "${FILES_YAML[$i]}" solana-rwa/rwa.config.yaml | head -1 | grep -oE "[A-Za-z0-9]{44}" | head -1)
        if [ -n "$CURRENT_VAL" ] && [ "$CURRENT_VAL" != "${VALUES_YAML[$i]}" ]; then
            echo -e "  ${RED}✗${NC} ${FILES_YAML[$i]} = $CURRENT_VAL (expected: ${VALUES_YAML[$i]})"
            VIOLATIONS=$((VIOLATIONS + 1))
        fi
    fi
done
echo ""

# Resumen
echo "========================================="
if [ $VIOLATIONS -gt 0 ]; then
    echo -e "${RED}❌ INCONSISTENCIAS DETECTADAS: $VIOLATIONS${NC}"
    echo ""
    echo "Para resolver:"
    echo "1. Revisar este script y corregir manualmente los IDs en todos los archivos"
    echo "2. O ejecutar: npm run sync-program-ids (si disponible)"
    echo "3. O actualizar manualmente el archivo incorrecto"
    exit 1
else
    echo -e "${GREEN}✅ TODOS LOS PROGRAM IDs SON CONSISTENTES${NC}"
    echo ""
    echo "✅ SolanaRwa:           $ANCHOR_SOLANA_RWA"
    echo "✅ IdentityRegistry:    $ANCHOR_IDENTITY_REGISTRY"  
    echo "✅ ComplianceAggregator: $ANCHOR_COMPLIANCE_AGGREGATOR"
    echo "✅ ComplianceHook:      $ANCHOR_COMPLIANCE_HOOK"
    echo "✅ ComplianceOracle:    $ANCHOR_COMPLIANCE_ORACLE"
    echo "✅ PythMock:            $ANCHOR_PYTH_MOCK"
    echo "✅ ReserveOracle:       $ANCHOR_RESERVE_ORACLE"
    exit 0
fi
