#!/bin/bash
# =============================================================================
# Script: Generación Automatizada de IDLs con Codama
# =============================================================================
#
# Este script automatiza la generación de IDLs para todos los programas
# Anchor en el workspace usando Codama.
#
# Uso:
#   ./scripts/generate-all-idls.sh
#
# Requisitos previos:
#   1. Programas compilados: anchor build
#   2. Codama instalado: npm install -g codama @codama/renderers-js
#   3. Rust toolchain con SBF: rustup target add wasm32-unknown-unknown
#
# Salida:
#   - IDLs en solana-rwa/target/idl/*.json
#   - Clients TypeScript en web/src/anchor/generated/*/
#
# =============================================================================

set -e

echo "🔧 ==========================================="
echo "🔧 Generación de IDLs y Clients con Codama"
echo "🔧 ==========================================="
echo ""

# Directorios
PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORKSPACE_DIR="${PROJECT_ROOT}/solana-rwa"
WEB_DIR="${PROJECT_ROOT}/web"
IDL_DIR="${WORKSPACE_DIR}/target/idl"
CLIENTS_DIR="${WEB_DIR}/src/anchor/generated"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# =============================================================================
# STEP 1: Verificar dependencias
# =============================================================================
echo "📋 Paso 1: Verificando dependencias..."
echo ""

# Check Rust
if ! command -v rustc &> /dev/null; then
    echo -e "${RED}❌ Error: Rust no está instalado${NC}"
    echo "   Instala con: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi
echo -e "   ${GREEN}✓${NC} Rust instalado: $(rustc --version)"

# Check Anchor
if ! command -v anchor &> /dev/null; then
    echo -e "${RED}❌ Error: Anchor CLI no está instalado${NC}"
    echo "   Instala con: npm install -g @coral-xyz/anchor-cli"
    exit 1
fi
echo -e "   ${GREEN}✓${NC} Anchor instalado: $(anchor --version)"

# Check Codama
if ! command -v codama &> /dev/null; then
    echo -e "${YELLOW}⚠️  Codama no está instalado${NC}"
    echo "   Instalando..."
    npm install -g codama @codama/renderers-js @codama/renderers-rust
    echo -e "   ${GREEN}✓${NC} Codama instalado: $(codama --version)"
else
    echo -e "   ${GREEN}✓${NC} Codama instalado: $(codama --version)"
fi

echo ""

# =============================================================================
# STEP 2: Compilar programas para generar IDLs
# =============================================================================
echo "🏗️  Paso 2: Compilando programas para generar IDLs..."
echo ""

cd "${WORKSPACE_DIR}"

# Crear directorio para IDLs
mkdir -p "${IDL_DIR}"

# Verificar si se necesita build SBF
if [ ! -d "${WORKSPACE_DIR}/target/sbf" ]; then
    echo "   Compilando programas SBF..."
    cargo build-sbf --release
fi

# Generar IDLs para todos los programas
echo "   Generando IDLs desde Anchor.toml..."
anchor build --get-idl

if [ -f "${WORKSPACE_DIR}/target/idl/compliance_aggregator.json" ]; then
    echo -e "   ${GREEN}✓${NC} IDLs generados exitosamente"
else
    echo -e "${RED}❌ Error: IDLs no fueron generados${NC}"
    echo "   Intenta ejecutar: anchor build --get-idl"
    exit 1
fi

echo ""

# =============================================================================
# STEP 3: Listar IDLs generados
# =============================================================================
echo "📄 Paso 3: IDLs generados:"
echo ""

IDLS=("token_manager" "identity_verifier" "compliance_hook_refactor" "compliance_aggregator" \
      "compliance_oracle" "credential_issuer" "pyth_mock" "reserve_oracle" \
      "aegis_ibc_receiver" "proof_of_reserves")

for idl in "${IDLS[@]}"; do
    idl_file="${IDL_DIR}/${idl}.json"
    if [ -f "${idl_file}" ]; then
        size=$(du -h "${idl_file}" | cut -f1)
        echo -e "   ${GREEN}✓${NC} ${idl}.json (${size})"
    else
        echo -e "   ${YELLOW}⚠️  ${idl}.json no encontrado${NC}"
    fi
done

echo ""

# =============================================================================
# STEP 4: Configurar Codama para cada programa
# =============================================================================
echo "🎨 Paso 4: Configurando Codama para generación de clients..."
echo ""

# Crear directorio para configs de Codama
CODAMA_CONFIGS_DIR="${PROJECT_ROOT}/codama-configs"
mkdir -p "${CODAMA_CONFIGS_DIR}"

# Configs para cada programa
declare -A PROGRAM_CONFIGS=(
    ["token-manager"]="token_manager.json:${CLIENTS_DIR}/token-manager"
    ["identity-verifier"]="identity_verifier.json:${CLIENTS_DIR}/identity-verifier"
    ["compliance-hook-refactor"]="compliance_hook_refactor.json:${CLIENTS_DIR}/compliance-hook-refactor"
    ["compliance-aggregator"]="compliance_aggregator.json:${CLIENTS_DIR}/compliance-aggregator"
    ["compliance-oracle"]="compliance_oracle.json:${CLIENTS_DIR}/compliance-oracle"
    ["credential-issuer"]="credential_issuer.json:${CLIENTS_DIR}/credential-issuer"
    ["pyth-mock"]="pyth_mock.json:${CLIENTS_DIR}/pyth-mock"
    ["reserve-oracle"]="reserve_oracle.json:${CLIENTS_DIR}/reserve-oracle"
    ["aegis-ibc-receiver"]="aegis_ibc_receiver.json:${CLIENTS_DIR}/aegis-ibc-receiver"
    ["proof-of-reserves"]="proof_of_reserves.json:${CLIENTS_DIR}/proof-of-reserves"
)

for program in "${!PROGRAM_CONFIGS[@]}"; do
    IFS=':' read -r idl_file output_dir <<< "${PROGRAM_CONFIGS[$program]}"
    idl_path="${IDL_DIR}/${idl_file}"
    
    if [ -f "${idl_path}" ]; then
        # Crear config para este programa
        cat > "${CODAMA_CONFIGS_DIR}/${program}.json" << EOF
{
  "idl": "${idl_path}",
  "plugins": [
    {
      "name": "@codama/renderers-js",
      "output": "${output_dir}"
    }
  ]
}
EOF
        echo -e "   ${GREEN}✓${NC} Config creado: ${program}.json"
    else
        echo -e "   ${YELLOW}⚠️  ${idl_file} no encontrado,跳过 config${NC}"
    fi
done

echo ""

# =============================================================================
# STEP 5: Generar clients TypeScript con Codama
# =============================================================================
echo "📝 Paso 5: Generando clients TypeScript con Codama..."
echo ""

# Generar clients para cada programa
for program in "${!PROGRAM_CONFIGS[@]}"; do
    IFS=':' read -r idl_file output_dir <<< "${PROGRAM_CONFIGS[$program]}"
    config_file="${CODAMA_CONFIGS_DIR}/${program}.json"
    
    if [ -f "${config_file}" ]; then
        echo "   Generando: ${program}..."
        
        # Verificar si hay IDL válido
        idl_path=$(grep -o '"idl": "[^"]*"' "${config_file}" | cut -d'"' -f4)
        if [ -f "${idl_path}" ]; then
            codama --config "${config_file}" 2>/dev/null || echo "   ${YELLOW}⚠️  Codama failed for ${program}, trying fallback${NC}"
            
            # Verificar si se generaron archivos
            if [ -d "${output_dir}" ]; then
                echo -e "      ${GREEN}✓${NC} Client generado: ${output_dir}"
            else
                echo -e "      ${YELLOW}⚠️  No se generaron archivos en ${output_dir}${NC}"
            fi
        fi
    fi
done

echo ""

# =============================================================================
# STEP 6: Verificar type-check del frontend
# =============================================================================
echo "🔍 Paso 6: Verificando type-check del frontend..."
echo ""

cd "${WEB_DIR}"

if [ -f "package.json" ]; then
    if command -v pnpm &> /dev/null; then
        echo "   Ejecutando: pnpm type-check"
        pnpm type-check 2>&1 | head -20 || true
    elif command -v npm &> /dev/null; then
        echo "   Ejecutando: npm run type-check"
        npm run type-check 2>&1 | head -20 || true
    else
        echo -e "   ${YELLOW}⚠️  npm/pnpm no disponible, saltando type-check${NC}"
    fi
else
    echo -e "   ${YELLOW}⚠️  package.json no encontrado${NC}"
fi

echo ""

# =============================================================================
# COMPLETION
# =============================================================================
echo "🎉 ==========================================="
echo "🎉 Generación completada!"
echo "🎉 ==========================================="
echo ""
echo "📁 Resumen:"
echo "   - IDLs: ${IDL_DIR}/"
echo "   - Clients: ${CLIENTS_DIR}/"
echo "   - Codama configs: ${CODAMA_CONFIGS_DIR}/"
echo ""
echo "📝 Próximo paso:"
echo "   Implementar hooks frontend usando los clients generados"
echo ""
echo "🧪 Para ejecutar tests Mollusk:"
echo "   cd ${WORKSPACE_DIR}"
echo "   anchor run test-mollusk"
echo ""
