#!/bin/bash
# Cross-platform build script for troyman

set -e

echo "🔨 Building troyman for multiple platforms..."

# Build for Linux (native)
echo "📋 Building for Linux (native)..."
cargo build --release

# Build for Windows
echo "🪟 Building for Windows..."
cargo build --target x86_64-pc-windows-gnu --release

echo "✅ Build complete!"
echo ""
echo "📁 Output locations:"
echo "  Linux binary:   target/release/troyman"
echo "  Windows binary: target/x86_64-pc-windows-gnu/release/troyman.exe"
echo ""
echo "🚀 You can now distribute these binaries to their respective platforms!"
