#!/bin/bash

# Build script for WASM crypto module
# This builds only the bundler target which is used by the frontend

echo "Building WASM crypto module..."

# Install wasm-pack if not already installed
if ! command -v wasm-pack &> /dev/null; then
    echo "wasm-pack not found. Installing..."
    cargo install wasm-pack
fi

# Build for bundler (webpack, rollup, etc.) - this is what quick-deploy.sh uses
echo "Building for bundler target (used by frontend)..."
wasm-pack build --target bundler --release

echo "Build complete!"
echo "Bundler package: pkg/"

# Display package size
echo ""
echo "Package size:"
ls -lh pkg/*.wasm 2>/dev/null || echo "No WASM files found in pkg/"

# Optional: Build other targets (uncomment if needed)
# echo "Building for web target..."
# wasm-pack build --target web --out-dir pkg-web --release
#
# echo "Building for Node.js target..."
# wasm-pack build --target nodejs --out-dir pkg-node --release
