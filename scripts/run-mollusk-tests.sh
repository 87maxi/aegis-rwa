#!/bin/bash
# =============================================================================
# Script: Ejecución de Tests con Mollusk
# =============================================================================
#
# Este script ejecuta los tests Mollusk para todos los programas Anchor.
#
# Uso:
#   ./scripts/run-mollusk-tests.sh [test-filter]
#
# Ejemplos:
#   ./scripts/run-mollusk-tests.sh         # Todos los tests
#   ./scripts/run-mollusk-tests.sh token   # Tests que contienen "token"
#   ./scripts/run-mollusk-tests.sh security # Tests de seguridad
#
# =============================================================================

set -e

echo "🧪 ==========================================="
echo "🧪 Ejecutando Tests Mollusk"
echo "🧪 ==========================================="
echo ""

# Directorios
PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORKSPACE_DIR="${PROJECT_ROOT}/solana-rwa"
TESTS_DIR="${WORKSPACE_DIR}/tests"

cd "${WORKSPACE_DIR}"

# Filtros de tests
FILTER="${1:-}"

# Verificar Mollusk
if ! command -v mollusk &> /dev/null; then
    echo -e "⚠️  Mollusk no está instalado"
    echo "   Instalando @mollusk/prelude..."
    npm install -g @mollusk/prelude mollusk
fi

echo ""
echo "📂 Tests directory: ${TESTS_DIR}"
echo ""

# Listar archivos de test
echo "📋 Archivos de test encontrados:"
echo ""

TEST_FILES=$(find "${TESTS_DIR}" -name "*.bankrun.ts" -o -name "*.bankrun.js" 2>/dev/null || true)

if [ -z "${TEST_FILES}" ]; then
    echo "   No se encontraron archivos .bankrun.ts"
    echo ""
    echo "💡 Creando estructura de tests..."
    
    # Crear directorios para tests organizados
    mkdir -p "${TESTS_DIR}/token-manager"
    mkdir -p "${TESTS_DIR}/identity-verifier"
    mkdir -p "${TESTS_DIR}/compliance-hook-refactor"
    mkdir -p "${TESTS_DIR}/security"
    mkdir -p "${TESTS_DIR}/integration"
    
    echo -e "   ${GREEN}✓${NC} Estructura de tests creada"
fi

echo ""

# Contar tests
TEST_COUNT=$(echo "${TEST_FILES}" | wc -l | tr -d ' ')
echo "   Encontrados: ${TEST_COUNT} archivos de test"
echo ""

# Executar tests
if [ ! -z "${FILTER}" ]; then
    echo "🔍 Ejecutando tests con filtro: ${FILTER}"
    mollusk run --filter "${FILTER}"
else
    echo "🚀 Ejecutando todos los tests Mollusk..."
    mollusk run
fi

echo ""
echo "✅ Tests completados"
echo ""

# Summary
echo "📊 Resumen:"
echo "   - Test files: ${TEST_COUNT}"
echo "   - Directorio: ${TESTS_DIR}"
echo ""
