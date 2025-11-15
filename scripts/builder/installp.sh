#!/bin/bash
set -euo pipefail

echo "🚀 Download starting..."

TEMP_DIR="$HOME/.dur/pkgtemp"
# trap 'rm -rf "$TEMP_DIR" 2>/dev/null || true; exit' EXIT INT TERM

# Usage: name ver sha source deps

pkg_name="$1"
pkg_ver="$2"
pkg_idir="$TEMP_DIR/$pkg_name-$pkg_ver"
pkg_sha="$3"
pkg_source="$4"
pkg_deps="$5"
# pkg_build=""
# pkg_pst_inst="{}"

echo "📦 Installing: $pkg_name@$pkg_ver"

# Dependencies 
if [ -n "$pkg_deps" ]; then
    echo "📋 Installing dependencies: $pkg_deps"
    sudo apt update -qq
    sudo apt install -y $pkg_deps || {{
        echo "❌ Dependency installation failed!"
        return 1
    }}
else
    echo "ℹ️  No dependencies required"
fi

echo "⬇️  Downloading source..."

mkdir -p "$pkg_idir" && cd "$pkg_idir"

curl -fsSL "$pkg_source" | tee package.tar.gz | \
    sha256sum -c <(echo "$pkg_sha  -") > /dev/null || {{
    echo "❌ Download/Hash verification failed!"
    return 1
}}

echo "📂 Extracting package..."
tar -xzf package.tar.gz --strip-components=1 || {{
    echo "❌ Extraction failed!"
    return 1
}}

echo "✅ $pkg_name@$pkg_ver installed successfully!"
