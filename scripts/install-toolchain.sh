#!/bin/bash
# =============================================================================
# Install Toolchain Script
# =============================================================================
# Este script instala automáticamente cargo y configura el PATH correctamente

set -e

echo "=========================================="
echo "RWA Protocol - Toolchain Installer"
echo "=========================================="

# Check if cargo exists
if command -v cargo &> /dev/null; then
    echo "✅ cargo ya está instalado"
    cargo --version
else
    echo "⚠️  cargo no encontrado en PATH"
    
    # Check if Rust is installed in default location
    if [ -f "$HOME/.cargo/bin/cargo" ]; then
        echo "✅ cargo encontrado en $HOME/.cargo/bin/cargo"
        export PATH="$HOME/.cargo/bin:$PATH"
        export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
        echo "✅ PATH actualizado"
    else
        echo "⚠️  cargo no encontrado, intentando instalar..."
        
        # Check if rustup is available
        if command -v rustup &> /dev/null; then
            echo "✅ rustup disponible, instalando toolchain..."
            rustup install stable --profile minimal
            rustup default stable
            echo "✅ Rust toolchain installed"
        else
            echo "⚠️  rustup no disponible, instalando..."
            curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
            
            # Source the cargo env
            source $HOME/.cargo/env
            
            echo "✅ Rust installation initiated"
        fi
    fi
fi

# Verify Solana CLI
if ! command -v solana &> /dev/null; then
    echo "⚠️  Solana CLI no encontrado"
    
    if [ -f "$HOME/.local/share/solana/install/active_release/bin/solana" ]; then
        echo "✅ Solana CLI encontrado en ~/.local/share/solana/"
        export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
        echo "✅ PATH actualizado"
    else
        echo "⚠️  Solana CLI no encontrado, instalando..."
        sh -c "$(curl -sSfL https://release.solana.com/v1.18.18/install)"
        export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
        echo "✅ Solana CLI installed"
    fi
fi

# Verify final installation
echo -e "\n=== Verificación Final ==="
if command -v cargo &> /dev/null; then
    echo "✅ cargo: $(cargo --version)"
else
    echo "❌ cargo still not available"
fi

if command -v solana &> /dev/null; then
    echo "✅ solana: $(solana --version)"
else
    echo "❌ solana still not available"
fi

# Save PATH configuration
echo -e "\n=== Configuración Persistente ==="
cat >> ~/.bashrc << 'EOF'

# RWA Protocol Solana - Toolchain PATH
export PATH="$HOME/.cargo/bin:$PATH"
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
EOF

echo "✅ PATH configuration added to ~/.bashrc"
echo -e "\n=========================================="
echo "Toolchain Setup Complete!"
echo "Please run: source ~/.bashrc"
echo "=========================================="
