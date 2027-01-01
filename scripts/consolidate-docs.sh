#!/bin/bash

# AEGIS RWA - Documentation Consolidation Script
# This script consolidates all documentation into /docs and removes scattered markdown files

set -e

PROJECT_ROOT="/home/maxi/Documentos/source/codecrypto/rust/aegis-rwa"
DOCS_DIR="$PROJECT_ROOT/docs"
TEMP_DOCS_DIR="$DOCS_DIR/consolidation-temp"

echo "📚 AEGIS RWA - Documentation Consolidation"
echo "=========================================="
echo ""

# Create temp directory for consolidation
mkdir -p "$TEMP_DOCS_DIR"

# Counter for moved files
MOVED_COUNT=0
SKIPPED_COUNT=0
DELETED_COUNT=0

# List of important documents to move to docs/09-audit-reports/
echo "📋 Moving important documents to /docs/09-audit-reports/..."

# Audit and report files
AUDIT_FILES=(
    "AUDITORIA_COMPLETA_30DIC2026.md"
    "AUDITORIA_COMPLETA_CODO_30DIC2026.md"
    "AUDITORIA_COMPLETA_FINAL_29DIC2026.md"
    "AUDITORIA_CONSOLIDADA_FINAL_01ENE2027.md"
    "AUDITORIA_EXHAUSTIVA_01ENE2027.md"
    "AUDITORIA_EXHAUSTIVA_IMPLEMENTACION_29DIC2026.md"
    "AUDITORIA_FINAL_RESOLUCION_30DIC2026.md"
)

for file in "${AUDIT_FILES[@]}"; do
    if [ -f "$PROJECT_ROOT/$file" ]; then
        cp "$PROJECT_ROOT/$file" "$DOCS_DIR/09-audit-reports/"
        echo "  ✓ Moved: $file"
        ((MOVED_COUNT++))
    fi
done

# Session reports
SESSION_FILES=(
    "AUDITORIA_SESSION_23_FINAL.md"
    "AUDITORIA_SESSION_23_CONSOLIDADO.md"
    "AUDITORIA_SESSION_23_PROGRESO.md"
    "CONSOLIDATION_STATE_03ENE2027.md"
    "CLOSURE_REPORT_SESSION_24.md"
    "SESSION_24_CONCLUSION.md"
    "SESSION_24_STATE_SUMMARY.md"
)

for file in "${SESSION_FILES[@]}"; do
    if [ -f "$PROJECT_ROOT/$file" ]; then
        cp "$PROJECT_ROOT/$file" "$DOCS_DIR/09-audit-reports/"
        echo "  ✓ Moved: $file"
        ((MOVED_COUNT++))
    fi
done

# State and verification reports
STATE_FILES=(
    "CHECKLIST_FINAL_03ENE2027.md"
    "CONSOLIDATION_STATE_03ENE2027.md"
    "ESTADO_FINAL_COMPLETO_03ENE2027.md"
    "RESUMEN_EJECUTIVO_03ENE2027.md"
    "VERIFICACION_TESTES_01ENE2027.md"
)

for file in "${STATE_FILES[@]}"; do
    if [ -f "$PROJECT_ROOT/$file" ]; then
        cp "$PROJECT_ROOT/$file" "$DOCS_DIR/09-audit-reports/"
        echo "  ✓ Moved: $file"
        ((MOVED_COUNT++))
    fi
done

# Implementation and plan files
IMPLEMENTATION_FILES=(
    "CHANGELOG.md"
)

for file in "${IMPLEMENTATION_FILES[@]}"; do
    if [ -f "$PROJECT_ROOT/$file" ]; then
        cp "$PROJECT_ROOT/$file" "$DOCS_DIR/"
        echo "  ✓ Moved: $file"
        ((MOVED_COUNT++))
    fi
done

# Clean up duplicated files in 09-audit-reports
echo ""
echo "🧹 Cleaning up duplicate audit reports..."
DUPLICATE_FILES=(
    "AUDITORIA_CORRECCIONES_01ENE2027.md"
    "AUDITORIA_CONSISTENCIA_FINAL_01ENE2027.md"
    "AUDITORIA_SESSION_23_PROGRESO.md"
    "AUDITORIA_SESSION_23_CONSOLIDADO.md"
    "AUDITORIA_SESSION_23_FINAL.md"
    "CONSOLIDATION_STATE_03ENE2027.md"
    "ESTADO_FINAL_COMPLETO_03ENE2027.md"
    "RESUMEN_EJECUTIVO_03ENE2027.md"
    "SESSION_24_CONCLUSION.md"
    "SESSION_24_STATE_SUMMARY.md"
    "VERIFICACION_TESTES_01ENE2027.md"
    "CHECKLIST_FINAL_03ENE2027.md"
    "CLOSURE_REPORT_SESSION_24.md"
)

for file in "${DUPLICATE_FILES[@]}"; do
    if [ -f "$PROJECT_ROOT/$file" ]; then
        rm "$PROJECT_ROOT/$file"
        echo "  ✓ Deleted: $file"
        ((DELETED_COUNT++))
    fi
done

# Clean up old implementation/phase files (already documented in docs/)
OLD_FILES=(
    "AUDITORIA_COMPLETA_30DIC2026.md"
    "AUDITORIA_COMPLETA_CODO_30DIC2026.md"
    "AUDITORIA_COMPLETA_FINAL_29DIC2026.md"
    "AUDITORIA_EXHAUSTIVA_01ENE2027.md"
    "AUDITORIA_EXHAUSTIVA_IMPLEMENTACION_29DIC2026.md"
    "AUDITORIA_FINAL_RESOLUCION_30DIC2026.md"
    "AUDITORIA_CONSOLIDADA_FINAL_01ENE2027.md"
    "AUDITORIA_CONSISTENCIA_FINAL_01ENE2027.md"
    "FASE0_COMPLETE_SUMMARY_29DIC2026.md"
    "FASES_0_1_COMPLETAS_REPORTE_FINAL_29DIC2026.md"
    "FASES_2_7_IMPLEMENTACION_PLAN_29DIC2026.md"
    "FASE3_MOLLUSK_TESTS_COMPLETE_29DIC2026.md"
    "FASE7_COMMITS_DESCRIPTIVOS_29DIC2026.md"
    "COMMIT_FASE0_2_PYTH_MOCK.md"
    "COMMIT_FASE1_2_DEPRECATION.md"
    "COMMIT_FASE1_1_TRANSFER_HOOK.md"
    "COMMIT_FASE2_IBC_RECEIVER.md"
    "COMMIT_FASE3_PROOF_OF_RESERVES.md"
    "COMMIT_FASES_4_7_COMPLETE.md"
    "COMMIT_IDL_GENERATION_AND_HOOKS_IMPLEMENTATION.md"
    "IMPLEMENTACION_COMPLETA_FASES_0-7_29DIC2026.md"
    "IMPLEMENTACION_COMPLETA_FINAL_29DIC2026.md"
    "IMPLEMENTATION_COMPLETE_SUMMARY.md"
    "FINAL_IMPLEMENTATION_REPORT.md"
    "FINAL_AUDIT_REPORT_30DIC2026.md"
    "FINAL_COMPLETE_AUDIT_REPORT_30DIC2026.md"
    "FINAL_AUDIT_SUMMARY_30DIC2026.md"
    "FINAL_SESSION_REPORT_30DIC2026.md"
    "FINAL_SYSTEM_STABILITY_REPORT_30DIC2026.md"
    "FINAL_AUDIT_SUMMARY_30DIC2026.md"
    "STABILITY_REPORT_30DIC2026.md"
    "TWELVE_HOUR_STABILITY_REPORT_30DIC2026.md"
    "DEEP_CODE_AUDIT_30DIC2026.md"
    "CRITICAL_FIXES_REPORT_30DIC2026.md"
    "COMPLETE_SYSTEM_STABILIZATION_30DIC2026.md"
    "EXECUTIVE_SUMMARY_30DIC2026.md"
    "SESION_15_01ENE2027.md"
    "SESION_CONTINUACIÓN_01ENE2027.md"
    "VERIFICACION_CONSISTENCIA_01ENE2027.md"
    "VERIFICACION_CONSISTENCIA_01ENE2027_FINAL.md"
    "VERIFICACION_CONSISTENCIA_ACTUALIZADA_01ENE2027.md"
    "COMPILACION_IDL_DEPLOY_REPORT_01ENE2027.md"
    "ESTADO_PROYECTO_01ENE2027.md"
    "REPORT_SESSION_16_01ENE2027.md"
    "CONSOLIDADO_SESSIONS_15-16_01ENE2027.md"
    "RESUMEN_FINAL_SESSION_16_01ENE2027.md"
    "PROGRESO_SESSION_17_01ENE2027.md"
    "REFACTORING_COMPLETE_01ENE2027.md"
    "WORKTREE_CONSOLIDATION_REPORT_01ENE2027.md"
    "ROADMAP_IMPROVE.md"
    "CI_CD_FIX_SUMMARY_30DIC2026.md"
)

for file in "${OLD_FILES[@]}"; do
    if [ -f "$PROJECT_ROOT/$file" ]; then
        rm "$PROJECT_ROOT/$file"
        echo "  ✓ Deleted: $file"
        ((DELETED_COUNT++))
    fi
done

# Clean up plan files
PLAN_FILES=(
    "PLAN_IMPLEMENTACION_FASES_0-7_29DIC2026.md"
    "PLAN_EJECUTIVO_FASES_3_7_29DIC2026.md"
    "PLAN_DE_IMPLEMENTACION_FASES_0-6.md"
    "PLAN_AUDITORIA_MEJORAS_CRITICAS.md"
    "PLAN_ACCION_SESSION16_01ENE2027.md"
    "MIGRACION_PYTH_MOCK_29DIC2026.md"
)

for file in "${PLAN_FILES[@]}"; do
    if [ -f "$PROJECT_ROOT/$file" ]; then
        rm "$PROJECT_ROOT/$file"
        echo "  ✓ Deleted: $file"
        ((DELETED_COUNT++))
    fi
done

# Delete old SESSION_X_REPORT files
for i in {2..5}; do
    if [ -f "$PROJECT_ROOT/SESSION_${i}_REPORT_30DIC2026.md" ]; then
        rm "$PROJECT_ROOT/SESSION_${i}_REPORT_30DIC2026.md"
        echo "  ✓ Deleted: SESSION_${i}_REPORT_30DIC2026.md"
        ((DELETED_COUNT++))
    fi
done

echo ""
echo "📊 Summary:"
echo "  ✓ Moved to /docs: $MOVED_COUNT files"
echo "  ✓ Deleted from root: $DELETED_COUNT files"
echo ""
echo "✅ Documentation consolidation complete!"
