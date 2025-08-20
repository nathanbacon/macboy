#!/bin/bash
set -e

echo "🌐 Starting development server..."

# Build WASM first
echo "📦 Building WebAssembly..."
./scripts/build-wasm-dev.sh

# Start a simple HTTP server for testing
echo "🚀 Starting HTTP server on port 8000..."
echo "🔗 Open http://localhost:8000/web/playground/ to test the interface"
echo "⏹️  Press Ctrl+C to stop the server"

# Use Python's built-in server
if command -v python3 &> /dev/null; then
    python3 -m http.server 8000
elif command -v python &> /dev/null; then
    python -m http.server 8000
else
    echo "❌ Python not found. Please install Python or use another HTTP server."
    exit 1
fi
