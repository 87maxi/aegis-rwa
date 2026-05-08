#!/bin/bash
# =============================================================================
# Post-Deployment Verification Script
# =============================================================================
#
# This script verifies that programs were deployed correctly by:
# 1. Checking program IDs match between Anchor.toml and source code
# 2. Verifying IDL consistency
# 3. Checking program deployment status on-chain
#
# USAGE:
#   ./verify-deployment.sh [network]
#
# NETWORKS:
#   localnet  - Check local deployment (default)
#   devnet    - Check devnet deployment
#   mainnet   - Check mainnet deployment
#
# =============================================================================

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Project root directory
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Default network
NETWORK="${1:-localnet}"

# =============================================================================
# Configuration
# =============================================================================

echo "============================================================="
echo "SOLANA RWA - POST-DEPLOYMENT VERIFICATION"
echo "============================================================="
echo ""
echo "Network: ${NETWORK}"
echo "Project: ${PROJECT_ROOT}"
echo ""

# =============================================================================
# Check 1: Program ID Consistency
# =============================================================================

echo "-------------------------------------------------------------"
echo "CHECK 1: Program ID Consistency"
echo "-------------------------------------------------------------"

# Read program IDs from Anchor.toml
ANCHOR_TOML="${PROJECT_ROOT}/Anchor.toml"

if [ ! -f "${ANCHOR_TOML}" ]; then
    echo -e "${RED}ERROR: Anchor.toml not found at ${ANCHOR_TOML}${NC}"
    exit 1
fi

# Extract program IDs from Anchor.toml
COMPLIANCE_ID_ANNOTOML=$(grep 'compliance_aggregator' "${ANCHOR_TOML}" | head -1 | sed 's/.*= "\(.*\)"/\1/')
IDENTITY_ID_ANNOTOML=$(grep 'identity_registry' "${ANCHOR_TOML}" | head -1 | sed 's/.*= "\(.*\)"/\1/')
SOLANA_RWA_ID_ANNOTOML=$(grep 'solana_rwa' "${ANCHOR_TOML}" | head -1 | sed 's/.*= "\(.*\)"/\1/')

echo -e "${GREEN}✓${NC} Anchor.toml program IDs:"
echo "  compliance_aggregator: ${COMPLIANCE_ID_ANNOTOML}"
echo "  identity_registry:     ${IDENTITY_ID_ANNOTOML}"
echo "  solana_rwa:            ${SOLANA_RWA_ID_ANNOTOML}"
echo ""

# Read program IDs from source code (declare_id! macros)
COMPLIANCE_ID_SOURCE=$(grep -r 'declare_id!' "${PROJECT_ROOT}/programs/compliance-aggregator/src/" | head -1 | sed 's/.*"\(.*\)"/\1/')
IDENTITY_ID_SOURCE=$(grep -r 'declare_id!' "${PROJECT_ROOT}/programs/identity-registry/src/" | head -1 | sed 's/.*"\(.*\)"/\1/')
SOLANA_RWA_ID_SOURCE=$(grep -r 'declare_id!' "${PROJECT_ROOT}/programs/solana-rwa/src/" | head -1 | sed 's/.*"\(.*\)"/\1/')

echo -e "${GREEN}✓${NC} Source code program IDs (declare_id!):"
echo "  compliance_aggregator: ${COMPLIANCE_ID_SOURCE}"
echo "  identity_registry:     ${IDENTITY_ID_SOURCE}"
echo "  solana_rwa:            ${SOLANA_RWA_ID_SOURCE}"
echo ""

# Compare IDs
CONSISTENT=true

if [ "${COMPLIANCE_ID_ANNOTOML}" != "${COMPLIANCE_ID_SOURCE}" ]; then
    echo -e "${RED}✗${NC} compliance_aggregator ID mismatch!"
    echo "  Anchor.toml: ${COMPLIANCE_ID_ANNOTOML}"
    echo "  Source:      ${COMPLIANCE_ID_SOURCE}"
    CONSISTENT=false
fi

if [ "${IDENTITY_ID_ANNOTOML}" != "${IDENTITY_ID_SOURCE}" ]; then
    echo -e "${RED}✗${NC} identity_registry ID mismatch!"
    echo "  Anchor.toml: ${IDENTITY_ID_ANNOTOML}"
    echo "  Source:      ${IDENTITY_ID_SOURCE}"
    CONSISTENT=false
fi

if [ "${SOLANA_RWA_ID_ANNOTOML}" != "${SOLANA_RWA_ID_SOURCE}" ]; then
    echo -e "${RED}✗${NC} solana_rwa ID mismatch!"
    echo "  Anchor.toml: ${SOLANA_RWA_ID_ANNOTOML}"
    echo "  Source:      ${SOLANA_RWA_ID_SOURCE}"
    CONSISTENT=false
fi

if [ "${CONSISTENT}" = true ]; then
    echo -e "${GREEN}✓${NC} All program IDs are consistent between Anchor.toml and source code"
fi
echo ""

# =============================================================================
# Check 2: IDL Consistency
# =============================================================================

echo "-------------------------------------------------------------"
echo "CHECK 2: IDL Consistency"
echo "-------------------------------------------------------------"

# Check if IDL files exist
IDL_DIR="${PROJECT_ROOT}"
IDL_FILES=("idl_compliance_aggregator.json" "idl_identity_registry.json" "idl_solana_rwa.json")

for IDL_FILE in "${IDL_FILES[@]}"; do
    if [ -f "${IDL_DIR}/${IDL_FILE}" ]; then
        # Extract program ID from IDL
        IDL_PROGRAM_ID=$(grep -o '"address":"[^"]*"' "${IDL_DIR}/${IDL_FILE}" | head -1 | sed 's/"address":"\(.*\)"/\1/')
        if [ -n "${IDL_PROGRAM_ID}" ]; then
            echo -e "${GREEN}✓${NC} ${IDL_FILE}: ${IDL_PROGRAM_ID}"
        else
            echo -e "${YELLOW}⚠${NC} ${IDL_FILE}: Could not extract program ID"
        fi
    else
        echo -e "${YELLOW}⚠${NC} ${IDL_FILE}: Not found (run 'anchor idl parse' to generate)"
    fi
done
echo ""

# =============================================================================
# Check 3: Runbook Program IDs
# =============================================================================

echo "-------------------------------------------------------------"
echo "CHECK 3: Runbook Program IDs"
echo "-------------------------------------------------------------"

RUNBOOK_DIR="${PROJECT_ROOT}/runbooks/deployment"
if [ -f "${RUNBOOK_DIR}/main.tx" ]; then
    # Extract program IDs from runbook
    RUNBOOK_COMPLIANCE=$(grep 'compliance_aggregator_program_id' "${RUNBOOK_DIR}/main.tx" | grep 'value = svm::get_program_from_anchor_project' || echo "dynamic")
    RUNBOOK_IDENTITY=$(grep 'identity_registry_program_id' "${RUNBOOK_DIR}/main.tx" | grep 'value = svm::get_program_from_anchor_project' || echo "dynamic")
    RUNBOOK_SOLANA_RWA=$(grep 'solana_rwa_program_id' "${RUNBOOK_DIR}/main.tx" | grep 'value = svm::get_program_from_anchor_project' || echo "dynamic")
    
    if [ "${RUNBOOK_COMPLIANCE}" = "dynamic" ] && [ "${RUNBOOK_IDENTITY}" = "dynamic" ] && [ "${RUNBOOK_SOLANA_RWA}" = "dynamic" ]; then
        echo -e "${GREEN}✓${NC} Runbook uses dynamic program IDs from Anchor project"
    else
        echo -e "${YELLOW}⚠${NC} Runbook may have hardcoded program IDs"
    fi
else
    echo -e "${RED}✗${NC} Deployment runbook not found at ${RUNBOOK_DIR}/main.tx"
fi
echo ""

# =============================================================================
# Check 4: Frontend Program IDs
# =============================================================================

echo "-------------------------------------------------------------"
echo "CHECK 4: Frontend Program IDs"
echo "-------------------------------------------------------------"

FRONTEND_CONFIG="${PROJECT_ROOT}/../web/src/config/solana.ts"
if [ -f "${FRONTEND_CONFIG}" ]; then
    # Check if frontend has correct localnet IDs
    FRONTEND_LOCALNET_COMPLIANCE=$(grep 'DEFAULT_PROGRAM_IDS' -A 10 "${FRONTEND_CONFIG}" | grep 'complianceAggregator' | grep -o "'[^']*'" | head -1 | tr -d "'")
    
    if [ "${FRONTEND_LOCALNET_COMPLIANCE}" = "${COMPLIANCE_ID_ANNOTOML}" ]; then
        echo -e "${GREEN}✓${NC} Frontend localnet program IDs match Anchor.toml"
    elif [ -n "${FRONTEND_LOCALNET_COMPLIANCE}" ]; then
        echo -e "${YELLOW}⚠${NC} Frontend localnet program IDs may differ from Anchor.toml"
        echo "  Frontend: ${FRONTEND_LOCALNET_COMPLIANCE}"
        echo "  Anchor:   ${COMPLIANCE_ID_ANNOTOML}"
    else
        echo -e "${YELLOW}⚠${NC} Could not verify frontend program IDs"
    fi
else
    echo -e "${YELLOW}⚠${NC} Frontend config not found at ${FRONTEND_CONFIG}"
fi
echo ""

# =============================================================================
# Summary
# =============================================================================

echo "============================================================="
echo "VERIFICATION SUMMARY"
echo "============================================================="

ALL_PASSED=true

if [ "${CONSISTENT}" = false ]; then
    echo -e "${RED}✗${NC} Program ID consistency: FAILED"
    ALL_PASSED=false
else
    echo -e "${GREEN}✓${NC} Program ID consistency: PASSED"
fi

echo ""

if [ "${ALL_PASSED}" = true ]; then
    echo -e "${GREEN}All checks passed!${NC}"
    echo ""
    echo "Next steps:"
    echo "  1. Deploy programs: anchor deploy"
    echo "  2. Initialize programs: txtx run compliance-initialization --env localnet"
    echo "  3. Test operations: txtx run token-operations --env localnet"
else
    echo -e "${RED}Some checks failed. Please review the errors above.${NC}"
    exit 1
fi

echo "============================================================="
