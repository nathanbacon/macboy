#!/bin/bash
set -e

echo "🚀 Building WebAssembly for production..."

# Build optimized WASM package from the macboy-wasm crate
cd crates/macboy-wasm
wasm-pack build --target web --release --out-dir ../../pkg

# Return to root directory
cd ../..

# Optimize the WASM file further if wasm-opt is available
if command -v wasm-opt &> /dev/null; then
    echo "🔧 Optimizing WASM with wasm-opt..."
    wasm-opt -Oz pkg/macboy_wasm_bg.wasm -o pkg/macboy_wasm_bg.wasm
else
    echo "⚠️  wasm-opt not found, skipping additional optimization"
    echo "💡 Install with: npm install -g wasm-opt"
fi

echo "📦 Production WASM package built successfully!"
echo "📊 WASM file size: $(du -h pkg/macboy_wasm_bg.wasm | cut -f1)"

echo "✅ Production build complete!"
