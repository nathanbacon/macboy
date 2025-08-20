#!/bin/bash
set -e

echo "🔨 Building WebAssembly for development..."

# Build WASM package
wasm-pack build --target web --dev --out-dir pkg

echo "📦 WASM package built successfully in pkg/"
echo "💡 You can now use this in your web application"

# Optional: Copy to a specific location if you have a React app
if [ -d "web/debugger/src" ]; then
    echo "📋 Copying WASM files to React app..."
    cp pkg/* web/debugger/src/wasm/ 2>/dev/null || echo "⚠️  React app not found, skipping copy"
fi

echo "✅ Build complete!"
