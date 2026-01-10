#!/bin/bash
# Start React dev server with WASM hot-reload

set -e

echo "🚀 Starting MacBoy Debugger in development mode..."

# Build WASM first
echo "📦 Building WASM module..."
./scripts/build-wasm-dev.sh

# Check if node_modules exists
if [ ! -d "web/debugger/node_modules" ]; then
    echo "📥 Installing dependencies..."
    cd web/debugger
    npm install
    cd ../..
fi

# Start Vite dev server
echo "🌐 Starting Vite dev server..."
cd web/debugger
npm run dev
