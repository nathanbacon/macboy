#!/bin/bash
set -e

echo "🚀 Building WebAssembly for production..."

# Build optimized WASM package
wasm-pack build --target web --release --out-dir pkg

# Optimize the WASM file further if wasm-opt is available
if command -v wasm-opt &> /dev/null; then
    echo "🔧 Optimizing WASM with wasm-opt..."
    wasm-opt -Oz pkg/gb_bg.wasm -o pkg/gb_bg.wasm
else
    echo "⚠️  wasm-opt not found, skipping additional optimization"
    echo "💡 Install with: npm install -g wasm-opt"
fi

echo "📦 Production WASM package built successfully!"
echo "📊 WASM file size: $(du -h pkg/gb_bg.wasm | cut -f1)"

echo "✅ Production build complete!"
