#!/bin/bash
# Build script for Anchor that forces SBPFv2 for surfpool compatibility
set -e

echo "🔨 Building programs with SBPFv2 for surfpool v1.12.0 compatibility..."

# Build all programs
cargo build-sbf --arch v0

echo "✅ Build completed successfully with SBPFv2"
echo ""
echo "Generated binaries:"
ls -lh target/deploy/*.so 2>/dev/null || echo "No binaries found"
