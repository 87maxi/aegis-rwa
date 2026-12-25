#!/bin/bash
# =============================================================================
# check-boundary.sh - RWA/Compliance Separation Validator
# =============================================================================
# 
# Objetivo: Asegurar que los programas RWA NO contengan código de compliance
#          y viceversa - manteniendo la separación de concerns
#
# Uso: ./check-boundary.sh
# Salida: 0 = OK, 1 = VIOLACIÓN DETECTADA
#
# Reglas de frontera:
# - RWA (aegis-rwa): Token-2022, asset-registry, backing
# - Compliance (aegis-compliance): identity, credentials, OFAC, PII
#
# Patrones prohibidos en RWA:
# - identity, credential, sanctioned, aml, pii, vault, circuits, prover
#
# =============================================================================

set -e

echo "=== Checking RWA/Compliance Separation Boundaries ==="

# Patrones prohibidos en RWA programs
FORBIDDEN_PATTERNS="identity-registry|credential-issuer|compliance-aggregator|sanction|aml|pii|vault|circuits|prover"

# Directorios a verificar
PROGRAMS_DIR="solana-rwa/programs"
WEB_DIR="web/src"

VIOLATIONS=0

echo ""
echo "🔍 Checking programs/ directory..."
echo "-----------------------------------"

# Verificar programas RWA
if [ -d "$PROGRAMS_DIR" ]; then
    # Contar coincidencias
    MATCHES=$(grep -rE "$FORBIDDEN_PATTERNS" "$PROGRAMS_DIR" 2>/dev/null | wc -l || echo "0")
    
    if [ "$MATCHES" -gt 0 ]; then
        echo "❌ VIOLATION: Found $MATCHES matches of forbidden patterns in programs/"
        echo ""
        echo "Pattern matches:"
        grep -rE "$FORBIDDEN_PATTERNS" "$PROGRAMS_DIR" 2>/dev/null || true
        echo ""
        echo "❌ These modules should be in aegis-compliance, not aegis-rwa"
        VIOLATIONS=$((VIOLATIONS + 1))
    else
        echo "✅ programs/: No forbidden patterns found"
    fi
else
    echo "⚠️  $PROGRAMS_DIR not found"
fi

echo ""
echo "🔍 Checking web/src directory..."
echo "-----------------------------------"

# Verificar web/src
if [ -d "$WEB_DIR" ]; then
    # Contar coincidencias (excluyendo test files y comentarios)
    MATCHES=$(grep -rE "$FORBIDDEN_PATTERNS" "$WEB_DIR" --include="*.ts" --include="*.tsx" 2>/dev/null | grep -v "test" | grep -v "//.*$FORBIDDEN_PATTERNS" | wc -l || echo "0")
    
    if [ "$MATCHES" -gt 0 ]; then
        echo "❌ VIOLATION: Found $MATCHES matches in web/src"
        echo ""
        echo "Matches:"
        grep -rE "$FORBIDDEN_PATTERNS" "$WEB_DIR" --include="*.ts" --include="*.tsx" 2>/dev/null | grep -v "test" | grep -v "//.*$FORBIDDEN_PATTERNS" || true
        echo ""
        echo "❌ These hooks/components should reference aegis-compliance, not be in RWA"
        VIOLATIONS=$((VIOLATIONS + 1))
    else
        echo "✅ web/src/: No forbidden patterns found"
    fi
else
    echo "⚠️  $WEB_DIR not found"
fi

echo ""
echo "==================================="

if [ "$VIOLATIONS" -gt 0 ]; then
    echo "❌ Boundary violations detected: $VIOLATIONS"
    echo ""
    echo "Fix required:"
    echo "1. Move identity/credential/compliance modules to aegis-compliance repo"
    echo "2. Update imports to use aegis-shared schema for cross-project communication"
    echo "3. RWA should only contain: Token-2022, asset-registry, backing logic"
    exit 1
else
    echo "✅ All boundaries respected"
    echo "✅ RWA/compliance separation maintained"
    exit 0
fi
