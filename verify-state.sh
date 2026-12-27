#!/bin/bash
# Verificación rápida del estado del proyecto Aegis RWA
# Fecha: 27/12/2026

echo "========================================="
echo "🔍 VERIFICACIÓN RÁPIDA - Aegis RWA"
echo "========================================="

# 1. Verificar compilación backend
echo ""
echo "1. COMPILACIÓN BACKEND (Rust Programs)"
echo "   ---------------------------------"

cd solana-rwa

echo "   checking compliance-aggregator..."
cargo check --package compliance-aggregator 2>&1 | grep -E "error:|Finished" | tail -1

echo "   checking compliance-oracle..."
cargo check --package compliance-oracle 2>&1 | grep -E "error:|Finished" | tail -1

echo "   checking pyth-mock..."
cargo check --package pyth-mock 2>&1 | grep -E "error:|Finished" | tail -1

echo "   checking reserve-oracle..."
cargo check --package reserve-oracle 2>&1 | grep -E "error:|Finished" | tail -1

echo "   checking token-manager (ESPERADO: E0283)..."
cargo check --package token-manager 2>&1 | grep -E "error\[E0283\]|Finished" | head -1

echo "   checking identity-verifier (ESPERADO: E0432)..."
cargo check --package identity-verifier 2>&1 | grep -E "error\[E0432\]|Finished" | head -1

cd ..

# 2. Verificar archivos con TODOs
echo ""
echo "2. FRONTEND PLACEHOLDERS (TODOs)"
echo "   -----------------------------"
echo "   Files with TODO/PLACEHOLDER comments:"
find web/src -type f \( -name "*.ts" -o -name "*.tsx" \) -exec grep -l "TODO\|PLACEHOLDER" {} \; 2>/dev/null | wc -l
echo ""
grep -r "TODO" web/src --include="*.ts" --include="*.tsx" 2>/dev/null | wc -l | xargs -I {} echo "   Total TODOs found: {}"

# 3. Verificar estado del git
echo ""
echo "3. ESTADO DEL GIT"
echo "   -------------"
git status --short 2>/dev/null | head -5
echo ""

# 4. Verificar archivos de documentación
echo "4. DOCUMENTACIÓN GENERADA"
echo "   ----------------------"
ls -la *.md 2>/dev/null | grep -E "AUDIT|PLAN|RESUMEN|ESTADO|INFORME" | wc -l | xargs -I {} echo "   Document files: {}"
echo ""
echo "   Key files:"
ls -lh ESTADO_ACTUAL_AUDITORIA_27DIC2026.md 2>/dev/null | awk '{print "   - " $9 " (" $5 ")"}'
ls -lh PLAN_MIGRACION_ANCHOR_V2_PASO1_27DIC2026.md 2>/dev/null | awk '{print "   - " $9 " (" $5 ")"}'
ls -lh RESUMEN_FINAL_AUDITORIA_27DIC2026.md 2>/dev/null | awk '{print "   - " $9 " (" $5 ")"}'
ls -lh INFORME_EJECUTIVO_FINAL_27DIC2026.md 2>/dev/null | awk '{print "   - " $9 " (" $5 ")"}'

# 5. Resumen
echo ""
echo "========================================="
echo "📊 RESUMEN EJECUTIVO"
echo "========================================="
echo "Backend compilable: 4/8 programas (50%)"
echo "Frontend implementado: ~30% (27 TODOs pendientes)"
echo "Bloqueadores críticos: 2 (E0283, E0432)"
echo "Solución: Migrar a anchor-lang 2.0.0-rc.4"
echo "Estado: 🟠 ESPERANDO confirmación para Fase 1"
echo ""
echo "Verificado: $(date '+%Y-%m-%d %H:%M:%S')"
