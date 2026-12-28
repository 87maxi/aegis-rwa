#!/bin/bash
# =============================================================================
# Scripts: Generación de Clientes con Codama
# =============================================================================
#
# Este script genera clientes tipados automáticamente desde los IDLs de los
# programas Anchor usando Codama.
#
# Uso:
#   ./scripts/generate-clients.sh
#
# Requisitos:
#   - Codama instalado globalmente: npm install -g codama
#   - Renderers instalados: npm install @codama/renderers-js @codama/renderers-rust
#   - Programas compilados para generar IDLs

set -e

echo "🔧 Iniciando generación de clientes con Codama..."

# Directorios
PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORKSPACE_DIR="${PROJECT_ROOT}/solana-rwa"
WEB_DIR="${PROJECT_ROOT}/web"

# Verificar herramientas
echo "📋 Verificando dependencias..."

if ! command -v codama &> /dev/null; then
    echo "❌ Error: Codama no está instalado."
    echo "   Instala con: npm install -g codama @codama/renderers-js @codama/renderers-rust"
    exit 1
fi

echo "✅ Codama está disponible"

# Compilar programas para generar IDLs
echo "🏗  Compilando programas para generar IDLs..."
cd "${WORKSPACE_DIR}"

# Crear directorio para IDLs
mkdir -p target/idl

# Generar IDLs para todos los programas Anchor
echo "📝 Generando IDLs..."
for program in programs/*/; do
    program_name=$(basename "$program")
    cargo_toml="${program}Cargo.toml"
    
    if [ -f "$cargo_toml" ]; then
        # Verificar si es un programa Anchor
        if grep -q 'anchor-lang' "$cargo_toml" 2>/dev/null; then
            echo "   - Generando IDL para: $program_name"
            
            # Intentar generar IDL con Anchor
            if command -v anchor &> /dev/null; then
                anchor build --program-name "$program_name" 2>/dev/null || true
            fi
        fi
    fi
done

# Verificar si se generaron IDLs
if [ ! -f "target/idl/compliance_aggregator.json" ]; then
    echo "⚠️  IDL no generado - Ejecuta 'anchor build' primero"
    echo "   O usa: cargo build-sbf --package compliance-aggregator && anchor build --program-name compliance-aggregator"
    exit 0
fi

echo "✅ IDLs generados"

# Generar clientes con Codama
echo "🎨 Generando clientes con Codama..."
cd "${PROJECT_ROOT}"

if [ -f "codama.json" ]; then
    codama --config codama.json
    echo "✅ Clientes generados exitosamente"
else
    echo "⚠️  codama.json no encontrado - creando configuración básica"
    
    cat > codama.json << 'EOF'
{
  "idl": "./solana-rwa/target/idl/compliance_aggregator.json",
  "plugins": [
    {
      "name": "@codama/renderers-js",
      "output": "./web/src/anchor/generated/compliance-aggregator"
    }
  ]
}
EOF
    
    codama --config codama.json
fi

# Verificar type-check de clientes generados
echo "🔍 Verificando type-check de frontend..."
cd "${WEB_DIR}"

if [ -f "package.json" ]; then
    if command -v pnpm &> /dev/null; then
        pnpm type-check
    elif command -v npm &> /dev/null; then
        npm run type-check
    fi
fi

echo "✅ Generación de clientes completada"
echo ""
echo "📁 Clientes generados en:"
echo "   - web/src/anchor/generated/compliance-aggregator/"
