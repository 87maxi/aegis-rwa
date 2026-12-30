#!/bin/bash
# =============================================================================
# Aegis RWA - Comprehensive Code Audit Script
# =============================================================================
# Esta auditoría analiza:
# 1. Hardcoded program IDs
# 2. Placeholder code sin implementación
# 3. Complejidad algorítmica en funciones críticas
# 4. Configuraciones duplicadas
# 5. Código legado sin implementación
# =============================================================================

set -e

PROJECT_ROOT="/home/maxi/Documentos/source/codecrypto/rust/aegis-rwa"
cd "$PROJECT_ROOT"

echo "=========================================="
echo "AUDITORÍA PROFUNDA - AEGIS RWA"
echo "Fecha: $(date)"
echo "=========================================="

# 1. Verificar Hardcoded Program IDs
echo ""
echo "=== 1. HARD CODED PROGRAM IDS ==="
echo "Buscando IDs de programa hardcoded (longer than 32 chars)..."
grep -rn "PublicKey\(.*[0-9a-f]\{43,\}\)" solana-rwa/programs/ --include="*.rs" 2>/dev/null || echo "  ✅ No hardcoded IDs found in programs"
grep -rn "str2bytes.*[0-9a-f]\{43,\}" solana-rwa/programs/ --include="*.rs" 2>/dev/null || echo "  ✅ No str2bytes hardcoded IDs found"

# 2. Placeholder Code Analysis
echo ""
echo "=== 2. PLACEHOLDER CODE ==="
echo "Buscando código placeholder sin implementación..."
echo "  Frontend hooks:"
grep -c "TODO.*implement" web/src/hooks/*.ts 2>/dev/null || echo "    ✅ No TODO implement placeholders in hooks"
grep -c "placeholder" web/src/hooks/*.ts 2>/dev/null || echo "    ✅ No placeholder comments in hooks"

echo "  Backend programs:"
grep -c "placeholder" solana-rwa/programs/**/*.rs 2>/dev/null || echo "    ✅ No placeholder comments in programs"

# 3. File Size Analysis (indicates potential complexity)
echo ""
echo "=== 3. COMPLEXITY - LARGE FILES (>500 lines) ==="
find solana-rwa/programs -name "*.rs" -type f | while read file; do
    lines=$(wc -l < "$file")
    if [ "$lines" -gt 500 ]; then
        echo "  ⚠️  $file: $lines lines"
    fi
done

# 4. Environment Variable Consistency
echo ""
echo "=== 4. CONFIGURATION CONSISTENCY ==="
echo "Checking .env.example format..."
if grep -q "NEXT_PUBLIC.*_PROGRAM_ID" .env.example 2>/dev/null; then
    echo "  ✅ Naming convention follows NEXT_PUBLIC_{NETWORK}_{PROGRAM}_PROGRAM_ID"
else
    echo "  ⚠️  Naming convention not found in .env.example"
fi

# 5. Dependency Analysis
echo ""
echo "=== 5. DEPENDENCY AUDIT ==="
echo "Checking for duplicate dependencies..."
node -e "
const fs = require('fs');
const path = require('path');

function findPackageJsons(dir) {
  const results = [];
  const files = fs.readdirSync(dir);
  
  for (const file of files) {
    const filePath = path.join(dir, file);
    const stat = fs.statSync(filePath);
    
    if (stat.isDirectory() && !['node_modules', 'target'].includes(file)) {
      results.push(...findPackageJsons(filePath));
    } else if (file === 'package.json') {
      results.push(filePath);
    }
  }
  
  return results;
}

const pkgFiles = findPackageJsons('.');
const allDeps = {};

pkgFiles.forEach(file => {
  const content = JSON.parse(fs.readFileSync(file, 'utf8'));
  const deps = {
    ...content.dependencies,
    ...content.devDependencies
  };
  
  Object.keys(deps).forEach(dep => {
    if (!allDeps[dep]) allDeps[dep] = [];
    allDeps[dep].push(file);
  });
});

const duplicates = Object.entries(allDeps).filter(([_, files]) => files.length > 1);
if (duplicates.length > 0) {
  console.log('  ⚠️  Duplicate dependencies found:');
  duplicates.forEach(([dep, files]) => {
    console.log('    ' + dep + ':');
    files.forEach(f => console.log('      - ' + f));
  });
} else {
  console.log('  ✅ No duplicate dependencies found');
}
" 2>/dev/null || echo "  ⚠️  Could not analyze dependencies"

# 6. Code Quality Checks
echo ""
echo "=== 6. CODE QUALITY ==="
echo "Checking for unused imports (potential dead code)..."
grep -rn "^import.*from.*['\"]@coral-xyz/anchor['\"]" solana-rwa/programs/ --include="*.rs" 2>/dev/null | head -5 || echo "  ✅ No unused anchor imports found"

echo "Checking for inconsistent error handling..."
grep -rn "Err\(\)" solana-rwa/programs/compliance*/src/ --include="*.rs" 2>/dev/null | head -5 || echo "  ✅ Error handling pattern checked"

# 7. Testing Coverage
echo ""
echo "=== 7. TESTING COVERAGE ==="
echo "Test files analysis:"
echo "  Bankrun tests:"
find solana-rwa/tests -name "*.bankrun.ts" -type f 2>/dev/null | wc -l | xargs echo "    Found:"
echo "  Integration tests:"
find solana-rwa/tests -name "*.test.ts" -type f 2>/dev/null | wc -l | xargs echo "    Found:"

# 8. Legacy Code Detection
echo ""
echo "=== 8. LEGACY CODE DETECTION ==="
echo "Looking for deprecated patterns..."
grep -rn "deprecated\|DEPRECATED\|LEGACY" solana-rwa/programs/ --include="*.rs" 2>/dev/null | head -10 || echo "  ✅ No deprecated code patterns found"

# 9. Security Check - Sensitive Data
echo ""
echo "=== 9. SECURITY CHECK ==="
echo "Checking for potential secrets in code..."
grep -rn "private_key\|secret_key\|seed_phrase" . --exclude-dir=node_modules --exclude-dir=target --exclude="*.md" 2>/dev/null | head -5 || echo "  ✅ No obvious secrets found"

echo ""
echo "=========================================="
echo "AUDITORÍA COMPLETADA"
echo "=========================================="
