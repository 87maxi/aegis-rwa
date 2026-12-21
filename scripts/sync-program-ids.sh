#!/bin/bash
# =============================================================================
# Sincronización de Program IDs - RWA Protocol
# =============================================================================
#
# Este script sincroniza los Program IDs entre:
#   1. Anchor.toml (fuente de verdad)
#   2. programs/solana-rwa/src/ids.rs
#   3. web/src/config/solana.ts
#   4. solana-rwa/txtx.yml
#
# Uso:
#   ./scripts/sync-program-ids.sh
#
# Salida:
#   Verificación de consistencia y actualización automática de archivos
# =============================================================================

set -e

# Colores
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

# Directorio del proyecto
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_ROOT"

echo -e "${BLUE}============================================================${NC}"
echo -e "${BLUE}Sincronización de Program IDs - RWA Protocol${NC}"
echo -e "${BLUE}============================================================${NC}\n"

# Paso 1: Extraer IDs de Anchor.toml
echo -e "${YELLOW}Paso 1: Extrayendo IDs de Anchor.toml...${NC}"

ANCHOR_COMPLIANCE=$(grep "compliance_aggregator" solana-rwa/Anchor.toml | awk -F'"' '{print $2}')
ANCHOR_RWA=$(grep "solana_rwa" solana-rwa/Anchor.toml | awk -F'"' '{print $2}')
ANCHOR_IDENTITY=$(grep "identity_registry" solana-rwa/Anchor.toml | awk -F'"' '{print $2}')

echo -e "${GREEN}✅ IDs extraídos:${NC}"
echo "   Compliance Aggregator: $ANCHOR_COMPLIANCE"
echo "   Solana RWA:            $ANCHOR_RWA"
echo "   Identity Registry:     $ANCHOR_IDENTITY"

# Paso 2: Actualizar ids.rs
echo -e "\n${YELLOW}Paso 2: Actualizando programs/solana-rwa/src/ids.rs...${NC}"

# Backup
cp solana-rwa/programs/solana-rwa/src/ids.rs solana-rwa/programs/solana-rwa/src/ids.rs.backup

# Actualizar SOLANA_RWA_PROGRAM_ID
sed -i "s/pub const SOLANA_RWA_PROGRAM_ID: &str = \".*\";/pub const SOLANA_RWA_PROGRAM_ID: \&str = \"$ANCHOR_RWA\";/g" \
    solana-rwa/programs/solana-rwa/src/ids.rs

# Actualizar IDENTITY_REGISTRY_PROGRAM_ID
sed -i "s/pub const IDENTITY_REGISTRY_PROGRAM_ID: &str = \".*\";/pub const IDENTITY_REGISTRY_PROGRAM_ID: \&str = \"$ANCHOR_IDENTITY\";/g" \
    solana-rwa/programs/solana-rwa/src/ids.rs

# Actualizar COMPLIANCE_AGGREGATOR_PROGRAM_ID
sed -i "s/pub const COMPLIANCE_AGGREGATOR_PROGRAM_ID: &str = \".*\";/pub const COMPLIANCE_AGGREGATOR_PROGRAM_ID: \&str = \"$ANCHOR_COMPLIANCE\";/g" \
    solana-rwa/programs/solana-rwa/src/ids.rs

echo -e "${GREEN}✅ ids.rs actualizado${NC}"

# Paso 3: Actualizar web/src/config/solana.ts
echo -e "\n${YELLOW}Paso 3: Actualizando web/src/config/solana.ts...${NC}"

if [ -f "web/src/config/solana.ts" ]; then
    cp web/src/config/solana.ts web/src/config/solana.ts.backup
    
    # Actualizar solanaRwa localnet ID
    sed -i 's/solanaRwa: "[^"]*"/solanaRwa: "'"$ANCHOR_RWA"'"/g' web/src/config/solana.ts
    
    # Actualizar identityRegistry localnet ID
    sed -i 's/identityRegistry: "[^"]*"/identityRegistry: "'"$ANCHOR_IDENTITY"'"/g' web/src/config/solana.ts
    
    # Actualizar complianceAggregator localnet ID
    sed -i 's/complianceAggregator: "[^"]*"/complianceAggregator: "'"$ANCHOR_COMPLIANCE"'"/g' web/src/config/solana.ts
    
    echo -e "${GREEN}✅ web/src/config/solana.ts actualizado${NC}"
else
    echo -e "${YELLOW}⚠️  web/src/config/solana.ts no encontrado, saltando...${NC}"
fi

# Paso 4: Actualizar txtx.yml
echo -e "\n${YELLOW}Paso 4: Actualizando solana-rwa/txtx.yml...${NC}"

if [ -f "solana-rwa/txtx.yml" ]; then
    cp solana-rwa/txtx.yml solana-rwa/txtx.yml.backup
    
    # Actualizar solana_rwa_program_id localnet
    sed -i 's/solana_rwa_program_id: "[^"]*"/solana_rwa_program_id: "'"$ANCHOR_RWA"'"/g' solana-rwa/txtx.yml
    
    # Actualizar identity_registry_program_id localnet
    sed -i 's/identity_registry_program_id: "[^"]*"/identity_registry_program_id: "'"$ANCHOR_IDENTITY"'"/g' solana-rwa/txtx.yml
    
    # Actualizar compliance_aggregator_program_id localnet
    sed -i 's/compliance_aggregator_program_id: "[^"]*"/compliance_aggregator_program_id: "'"$ANCHOR_COMPLIANCE"'"/g' solana-rwa/txtx.yml
    
    echo -e "${GREEN}✅ txtx.yml actualizado${NC}"
else
    echo -e "${YELLOW}⚠️  solana-rwa/txtx.yml no encontrado, saltando...${NC}"
fi

# Paso 5: Validar cambios
echo -e "\n${YELLOW}Paso 5: Validando consistencia...${NC}"

# Extraer IDs actualizados de ids.rs
IDS_RWA=$(grep "SOLANA_RWA_PROGRAM_ID" solana-rwa/programs/solana-rwa/src/ids.rs | awk -F'"' '{print $2}')
IDS_IDENTITY=$(grep "IDENTITY_REGISTRY_PROGRAM_ID" solana-rwa/programs/solana-rwa/src/ids.rs | awk -F'"' '{print $2}')
IDS_COMPLIANCE=$(grep "COMPLIANCE_AGGREGATOR_PROGRAM_ID" solana-rwa/programs/solana-rwa/src/ids.rs | awk -F'"' '{print $2}')

CONSISTENT=true

echo -e "${BLUE}Comparación de IDs:${NC}"

if [[ "$ANCHOR_RWA" == "$IDS_RWA" ]]; then
    echo -e "   ${GREEN}✅${NC} Solana RWA: IDs coinciden"
else
    echo -e "   ${RED}❌${NC} Solana RWA: IDs NO coinciden"
    echo "      Anchor.toml: $ANCHOR_RWA"
    echo "      ids.rs:      $IDS_RWA"
    CONSISTENT=false
fi

if [[ "$ANCHOR_IDENTITY" == "$IDS_IDENTITY" ]]; then
    echo -e "   ${GREEN}✅${NC} Identity Registry: IDs coinciden"
else
    echo -e "   ${RED}❌${NC} Identity Registry: IDs NO coinciden"
    echo "      Anchor.toml: $ANCHOR_IDENTITY"
    echo "      ids.rs:      $IDS_IDENTITY"
    CONSISTENT=false
fi

if [[ "$ANCHOR_COMPLIANCE" == "$IDS_COMPLIANCE" ]]; then
    echo -e "   ${GREEN}✅${NC} Compliance Aggregator: IDs coinciden"
else
    echo -e "   ${RED}❌${NC} Compliance Aggregator: IDs NO coinciden"
    echo "      Anchor.toml: $ANCHOR_COMPLIANCE"
    echo "      ids.rs:      $IDS_COMPLIANCE"
    CONSISTENT=false
fi

# Paso 6: Build verification
if [ "$CONSISTENT" = true ]; then
    echo -e "\n${YELLOW}Paso 6: Verificando build...${NC}"
    if cargo check --workspace --quiet 2>/dev/null; then
        echo -e "${GREEN}✅ cargo check exitoso${NC}"
    else
        echo -e "${RED}❌ cargo check falló${NC}"
        echo "   Revertiendo cambios..."
        cp solana-rwa/programs/solana-rwa/src/ids.rs.backup solana-rwa/programs/solana-rwa/src/ids.rs
        exit 1
    fi
fi

# Paso 7: Commit (opcional)
echo -e "\n${YELLOW}Paso 7: Resumen${NC}"

if [ "$CONSISTENT" = true ]; then
    echo -e "${GREEN}============================================================${NC}"
    echo -e "${GREEN}✅ SINCRONIZACIÓN COMPLETADA CON ÉXITO${NC}"
    echo -e "${GREEN}============================================================${NC}"
    echo -e "\n${BLUE}Procedimientos recomendados:${NC}"
    echo "1. Guardar changes:"
    echo "   git add ."
    echo "   git commit -m \"sync: synchronize program IDs from Anchor.toml\""
    echo ""
    echo "2. Testing:"
    echo "   cargo test --workspace"
    echo ""
    echo "3. Frontend testing:"
    echo "   cd web && npm run lint"
    echo ""
    echo "4. Backup files created:"
    echo "   - programs/solana-rwa/src/ids.rs.backup"
    echo "   - web/src/config/solana.ts.backup"
    echo "   - solana-rwa/txtx.yml.backup"
    echo ""
    echo "   Puedes eliminarlos si todo funciona correctamente:"
    echo "   rm *.backup"
else
    echo -e "${RED}============================================================${NC}"
    echo -e "${RED}❌ SINCRONIZACIÓN FALLIDA${NC}"
    echo -e "${RED}============================================================${NC}"
    echo -e "\n${RED}Los IDs no coinciden. Se han creado backups.${NC}"
    echo "Revisa el archivo .backup para restaurar si es necesario."
    exit 1
fi
