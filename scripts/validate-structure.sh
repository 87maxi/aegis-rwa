#!/bin/bash
# =============================================================================
# RWA Protocol - Estructura de Validación
# =============================================================================
# Este script valida la estructura actual del repositorio contra los criterios
# requeridos para iniciar la Fase 0: Scaffolding
#
# Uso:
#   ./scripts/validate-structure.sh
#
# Salida:
#   ✅ - Verificado exitosamente
#   ❌ - Error detectado
#   ⚠️  - Advertencia
#   ⏳  - Pendiente
# =============================================================================

set -e  # Salir en caso de error

# Colores para salida
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Contadores
TOTAL_CHECKS=0
PASSED_CHECKS=0
WARNINGS=0
ERRORS=0

# Función para imprimir resultado
print_result() {
    local status=$1
    local message=$2
    
    if [[ "$status" == "PASS" ]]; then
        echo -e "${GREEN}✅${NC} $message"
        ((PASSED_CHECKS++))
    elif [[ "$status" == "WARN" ]]; then
        echo -e "${YELLOW}⚠️  $message"
        ((WARNINGS++))
    elif [[ "$status" == "ERROR" ]]; then
        echo -e "${RED}❌${NC} $message"
        ((ERRORS++))
    else
        echo -e "${BLUE}⏳${NC} $message"
    fi
    
    ((TOTAL_CHECKS++))
}

# Función para imprimir encabezado
print_header() {
    echo -e "\n${BLUE}============================================================${NC}"
    echo -e "${BLUE}$1${NC}"
    echo -e "${BLUE}============================================================${NC}\n"
}

# =============================================================================
# SECCIÓN 1: Validación de Estructura de Directorios
# =============================================================================
print_header "SECCIÓN 1: Estructura de Directorios"

# 1.1 Verificar existencia de programa custom obsoleto
print_result "WARN" "Verificando programa custom obsoleto..."
if [ -d "solana-rwa/programs/solana-rwa" ]; then
    print_result "WARN" "⚠️  Programa custom 'solana-rwa/programs/solana-rwa' existe (debería ser eliminado)"
else
    print_result "PASS" "✅ Programa custom obsoleto eliminado"
fi

# 1.2 Verificar existencia de directorio programs/ modular
print_result "WARN" "Verificando estructura modular..."
if [ -d "solana-rwa/programs/compliance-hook" ] || [ -d "solana-rwa/programs/identity-registry" ]; then
    print_result "PASS" "✅ Directorios modularizados existentes"
else
    print_result "WARN" "⚠️  Estructura modular no completamente migrada"
fi

# 1.3 Verificar archivos IDL en raíz
print_result "WARN" "Verificando archivos IDL en raíz..."
IDL_COUNT=$(find . -maxdepth 1 -name "idl_*.json" 2>/dev/null | wc -l)
if [ "$IDL_COUNT" -gt 0 ]; then
    print_result "ERROR" "❌ Se encontraron $IDL_COUNT archivos IDL en raíz (deberían eliminarse o moverse)"
else
    print_result "PASS" "✅ No hay archivos IDL en raíz"
fi

# 1.4 Verificar existencia de deploy.sh obsoleto
print_result "WARN" "Verificando deploy.sh obsoleto..."
if [ -f "solana-rwa/deploy.sh" ]; then
    print_result "ERROR" "❌ deploy.sh existe (debería ser eliminado - reemplazado por txtx)"
else
    print_result "PASS" "✅ deploy.sh eliminado"
fi

# 1.5 Verificar existencia de txtx.yml
print_result "WARN" "Verificando txtx.yml..."
if [ -f "solana-rwa/txtx.yml" ]; then
    print_result "PASS" "✅ txtx.yml existe"
else
    print_result "ERROR" "❌ txtx.yml no existe"
fi

# 1.6 Verificar existencia de runbooks
print_result "WARN" "Verificando runbooks..."
RUNBOOK_COUNT=$(find solana-rwa/runbooks -name "*.tx" 2>/dev/null | wc -l)
if [ "$RUNBOOK_COUNT" -gt 0 ]; then
    print_result "PASS" "✅ $RUNBOOK_COUNT runbooks txtx encontrados"
else
    print_result "ERROR" "❌ No se encontraron runbooks txtx"
fi

# =============================================================================
# SECCIÓN 2: Validación de Program IDs
# =============================================================================
print_header "SECCIÓN 2: Consistencia de Program IDs"

# 2.1 Extraer IDs de Anchor.toml
ANCHOR_COMPLIANCE=$(grep "compliance_aggregator" solana-rwa/Anchor.toml | awk -F'"' '{print $2}')
ANCHOR_RWA=$(grep "solana_rwa" solana-rwa/Anchor.toml | awk -F'"' '{print $2}')
ANCHOR_IDENTITY=$(grep "identity_registry" solana-rwa/Anchor.toml | awk -F'"' '{print $2}')

# 2.2 Extraer IDs de ids.rs
IDS_COMPLIANCE=$(grep "COMPLIANCE_AGGREGATOR_PROGRAM_ID" solana-rwa/programs/solana-rwa/src/ids.rs | awk -F'"' '{print $2}')
IDS_RWA=$(grep "SOLANA_RWA_PROGRAM_ID" solana-rwa/programs/solana-rwa/src/ids.rs | awk -F'"' '{print $2}')
IDS_IDENTITY=$(grep "IDENTITY_REGISTRY_PROGRAM_ID" solana-rwa/programs/solana-rwa/src/ids.rs | awk -F'"' '{print $2}')

# 2.3 Comparar IDs
print_result "WARN" "Comparando Program IDs..."

if [[ "$ANCHOR_COMPLIANCE" != "$IDS_COMPLIANCE" ]]; then
    print_result "ERROR" "❌ Compliance Aggregator IDs no coinciden"
    print_result "WARN" "   Anchor.toml: $ANCHOR_COMPLIANCE"
    print_result "WARN" "   ids.rs:      $IDS_COMPLIANCE"
else
    print_result "PASS" "✅ Compliance Aggregator IDs coinciden"
fi

if [[ "$ANCHOR_RWA" != "$IDS_RWA" ]]; then
    print_result "ERROR" "❌ Solana RWA IDs no coinciden"
    print_result "WARN" "   Anchor.toml: $ANCHOR_RWA"
    print_result "WARN" "   ids.rs:      $IDS_RWA"
else
    print_result "PASS" "✅ Solana RWA IDs coinciden"
fi

if [[ "$ANCHOR_IDENTITY" != "$IDS_IDENTITY" ]]; then
    print_result "ERROR" "❌ Identity Registry IDs no coinciden"
    print_result "WARN" "   Anchor.toml: $ANCHOR_IDENTITY"
    print_result "WARN" "   ids.rs:      $IDS_IDENTITY"
else
    print_result "PASS" "✅ Identity Registry IDs coinciden"
fi

# =============================================================================
# SECCIÓN 3: Validación de Configuración de Herramientas
# =============================================================================
print_header "SECCIÓN 3: Configuración de Herramientas"

# 3.1 Verificar .editorconfig
print_result "WARN" "Verificando .editorconfig..."
if [ -f ".editorconfig" ]; then
    print_result "PASS" "✅ .editorconfig existe"
else
    print_result "WARN" "⚠️  .editorconfig no existe (recomendado para consistencia)"
fi

# 3.2 Verificar .gitignore actualizado
print_result "WARN" "Verificando .gitignore..."
if [ -f ".gitignore" ]; then
    if grep -q "\.anchor/" .gitignore && grep -q "target/" .gitignore && grep -q "\.next/" .gitignore; then
        print_result "PASS" "✅ .gitignore completo"
    else
        print_result "WARN" "⚠️  .gitignore podría necesitar actualización"
    fi
else
    print_result "ERROR" "❌ .gitignore no existe"
fi

# 3.3 Verificar pre-commit hooks
print_result "WARN" "Verificando pre-commit hooks..."
if [ -d ".git/hooks" ]; then
    if [ -f ".git/hooks/pre-commit" ]; then
        print_result "PASS" "✅ Pre-commit hooks configurados"
    else
        print_result "WARN" "⚠️  Pre-commit hooks no configurados"
    fi
else
    print_result "WARN" "⚠️  Directorio .git/hooks no encontrado"
fi

# =============================================================================
# SECCIÓN 4: Validación de Build
# =============================================================================
print_header "SECCIÓN 4: Validación de Build"

# 4.1 Verificar cargo.toml workspace
print_result "WARN" "Verificando Cargo.toml workspace..."
if grep -q "members =" solana-rwa/Cargo.toml; then
    print_result "PASS" "✅ Cargo.toml workspace configurado"
else
    print_result "ERROR" "❌ Cargo.toml workspace no configurado correctamente"
fi

# 4.2 Intentar cargo check (rápido)
print_result "WARN" "Ejecutando cargo check..."
cd solana-rwa
if cargo check --quiet 2>/dev/null; then
    print_result "PASS" "✅ cargo check exitoso"
else
    print_result "ERROR" "❌ cargo check falló"
    cd ..
    exit 1
fi
cd ..

# =============================================================================
# SECCIÓN 5: Validación de Frontend
# =============================================================================
print_header "SECCIÓN 5: Validación de Frontend"

# 5.1 Verificar package.json web
print_result "WARN" "Verificando web/package.json..."
if [ -f "web/package.json" ]; then
    print_result "PASS" "✅ web/package.json existe"
else
    print_result "ERROR" "❌ web/package.json no existe"
fi

# 5.2 Verificar Node_modules (si existen)
print_result "WARN" "Verificando dependencias frontend..."
if [ -d "web/node_modules" ]; then
    print_result "PASS" "✅ web/node_modules existe"
else
    print_result "WARN" "⚠️  web/node_modules no encontrado (ejecutar npm install)"
fi

# =============================================================================
# SECCIÓN 6: Validación de Tests
# =============================================================================
print_header "SECCIÓN 6: Tests y Cobertura"

# 6.1 Contar tests Rust
print_result "WARN" "Contando tests unitarios Rust..."
RUST_TESTS=$(grep -r "#\[test\]" solana-rwa/programs/*/src/*.rs 2>/dev/null | wc -l)
if [ "$RUST_TESTS" -gt 0 ]; then
    print_result "PASS" "✅ $RUST_TESTS tests unitarios Rust encontrados"
else
    print_result "WARN" "⚠️  Tests unitarios Rust no encontrados"
fi

# 6.2 Contar tests TypeScript
print_result "WARN" "Contando tests TypeScript..."
TS_TESTS=$(find solana-rwa/tests -name "*.ts" 2>/dev/null | wc -l)
if [ "$TS_TESTS" -gt 0 ]; then
    print_result "PASS" "✅ $TS_TESTS archivos de tests TypeScript encontrados"
else
    print_result "WARN" "⚠️  Tests TypeScript no encontrados"
fi

# =============================================================================
# SECCIÓN 7: Validación de Documentación
# =============================================================================
print_header "SECCIÓN 7: Documentación"

# 7.1 Verificar README.md
print_result "WARN" "Verificando README.md..."
if [ -f "README.md" ]; then
    print_result "PASS" "✅ README.md existe"
else
    print_result "ERROR" "❌ README.md no existe"
fi

# 7.2 Verificar documentación en docs/
print_result "WARN" "Verificando docs/..."
if [ -d "docs" ]; then
    DOC_COUNT=$(find docs -name "*.md" 2>/dev/null | wc -l)
    print_result "PASS" "✅ $DOC_COUNT documentos en docs/"
else
    print_result "WARN" "⚠️  docs/ no encontrado"
fi

# 7.3 Verificar ADRs
print_result "WARN" "Verificando ADRs..."
if [ -d "docs/architecture" ]; then
    ADR_COUNT=$(find docs/architecture -name "ADR*.md" 2>/dev/null | wc -l)
    if [ "$ADR_COUNT" -gt 0 ]; then
        print_result "PASS" "✅ $ADR_COUNT ADRs documentados"
    else
        print_result "WARN" "⚠️  ADRs directory existe pero sin ADRs"
    fi
else
    print_result "WARN" "⚠️  docs/architecture/ no encontrado (ADRs no documentados)"
fi

# =============================================================================
# Resumen Final
# =============================================================================
print_header "RESUMEN DE VALIDACIÓN"

echo "Total verificaciones: $TOTAL_CHECKS"
echo -e "${GREEN}Pasadas: $PASSED_CHECKS${NC}"
echo -e "${YELLOW}Advertencias: $WARNINGS${NC}"
echo -e "${RED}Errores: $ERRORS${NC}"

if [ "$ERRORS" -gt 0 ]; then
    echo -e "\n${RED}❌ VALIDACIÓN FALLIDA${NC}"
    echo "Se detectaron $ERRORS errores críticos que deben ser resueltos antes de continuar."
    echo -e "${YELLOW}Próximos pasos:${NC}"
    echo "1. Sincronizar Program IDs entre Anchor.toml e ids.rs"
    echo "2. Eliminar código obsoleto (solana-rwa custom, deploy.sh)"
    echo "3. Configurar herramientas (.editorconfig, .gitignore)"
    exit 1
elif [ "$WARNINGS" -gt 0 ]; then
    echo -e "\n${YELLOW}⚠️  VALIDACIÓN CON ADVERTENCIAS${NC}"
    echo "Se detectaron $WARNINGS advertencias que deberían ser resueltas."
    echo -e "${GREEN}El proyecto puede proceder pero se recomienda resolver las advertencias.${NC}"
    exit 0
else
    echo -e "\n${GREEN}✅ VALIDACIÓN EXITOSA${NC}"
    echo "Todos los checks pasaron. El proyecto está listo para Fase 1."
    exit 0
fi
