#!/bin/bash
set -e

echo "🔨 Building WebAssembly for development..."

# Ensure we're using rustup's toolchain, not Homebrew's rust
export PATH="$HOME/.cargo/bin:$PATH"

# Build WASM package from the macboy-wasm crate
cd crates/macboy-wasm
wasm-pack build --target web --dev --out-dir ../../pkg

# Return to root directory
cd ../..

echo "📦 WASM package built successfully in pkg/"
echo "💡 You can now use this in your web application"

# Copy to React debugger app if it exists
if [ -d "web/debugger/public/wasm" ]; then
    echo "📋 Copying WASM files to React debugger..."
    cp pkg/macboy_wasm* web/debugger/public/wasm/
    echo "✅ WASM files copied to web/debugger/public/wasm/"
fi

echo "✅ Build complete!"
