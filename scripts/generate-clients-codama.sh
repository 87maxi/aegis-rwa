#!/bin/bash
# =============================================================================
# Script: Generación de Clientes con Codama
# =============================================================================
# Genera clientes TypeScript desde IDLs de programas Anchor usando Codama

set -e

PROJECT_ROOT="$(cd "$(dirname "$0")" && pwd)"
WEB_DIR="${PROJECT_ROOT}/web"
IDL_DIR="${PROJECT_ROOT}/solana-rwa/target/idl"
GENERATED_DIR="${WEB_DIR}/src/anchor/generated"

echo "🔧 Iniciando generación de clientes con Codama v1.6.4"
echo "==========================================================="

# Crear directorio de salida
mkdir -p "${GENERATED_DIR}"

# Verificar IDLs
echo "📋 Verificando IDLs disponibles..."
IDL_COUNT=$(ls -1 "${IDL_DIR}"/*.json 2>/dev/null | wc -l)
echo "   ✓ ${IDL_COUNT} IDLs encontrados en ${IDL_DIR}"

# Lista de programas a generar
PROGRAMS=(
    "token-manager:token_manager"
    "identity-verifier:identity_verifier"
    "compliance-hook-refactor:compliance_hook_refactor"
    "aegis-ibc-receiver:aegis_ibc_receiver"
    "proof-of-reserves:proof_of_reserves"
    "pyth-mock:pyth_mock"
)

# Función para generar cliente
generate_client() {
    local program_name=$1
    local idl_file=$2
    
    local idl_path="${IDL_DIR}/${idl_file}.json"
    local output_dir="${GENERATED_DIR}/${program_name}"
    
    echo ""
    echo "🎨 Generando cliente para: ${program_name}"
    echo "   IDL: ${idl_path}"
    echo "   Output: ${output_dir}"
    
    if [ ! -f "${idl_path}" ]; then
        echo "   ⚠️  IDL no encontrado - skip"
        return 1
    fi
    
    # Crear directorio
    mkdir -p "${output_dir}"
    
    # Generar cliente con Codama
    codama run \
        --idl "${idl_path}" \
        --plugin "@codama/renderers-js" \
        --plugin-output "${output_dir}"
    
    echo "   ✅ Cliente generado exitosamente"
    return 0
}

# Generar clientes
FAILED=0
for prog in "${PROGRAMS[@]}"; do
    IFS=':' read -r name idl_file <<< "$prog"
    if ! generate_client "$name" "$idl_file"; then
        FAILED=$((FAILED + 1))
    fi
done

# Verificar resultados
echo ""
echo "==========================================================="
echo "📊 Resumen de generación"
echo "==========================================================="

TOTAL=${#PROGRAMS[@]}
SUCCESS=$((TOTAL - FAILED))

echo "   Total: ${TOTAL} programas"
echo "   ✅ Exitosos: ${SUCCESS}"
echo "   ❌ Fallidos: ${FAILED}"

# Listar clientes generados
echo ""
echo "📁 Clientes generados:"
for prog in "${PROGRAMS[@]}"; do
    IFS=':' read -r name idl_file <<< "$prog"
    output_dir="${GENERATED_DIR}/${name}"
    if [ -d "${output_dir}" ] && [ "$(ls -A "${output_dir}" 2>/dev/null)" ]; then
        echo "   ✓ ${name}/"
        ls -1 "${output_dir}"/*.ts 2>/dev/null | while read -r file; do
            echo "     - $(basename "$file")"
        done
    else
        echo "   ✗ ${name}/ - no generado"
    fi
done

# Type-check del frontend
echo ""
echo "🔍 Verificando type-check del frontend..."
cd "${WEB_DIR}"

if command -v pnpm &> /dev/null; then
    pnpm type-check
elif command -v npm &> /dev/null; then
    npm run type-check
else
    echo "   ⚠️  npm/pnpm no disponible - skipping type-check"
fi

echo ""
echo "==========================================================="
echo "✅ Generación de clientes completada"
echo "==========================================================="
echo ""
echo "📁 Ubicación de clientes:"
echo "   ${GENERATED_DIR}/"
echo ""
echo "📋 Archivos principales:"
echo "   - client.ts (unified client)"
echo "   - index.ts (exports)"
echo "   - *.ts (program-specific types and clients)"
echo ""
