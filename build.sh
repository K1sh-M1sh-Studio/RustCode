#!/bin/bash

set -e

echo "======================================="
echo "  Building RustCode"
echo "======================================="

read -p "Enter mode (release/debug) [release]: " mode

if [[ "${mode,,}" == "debug" ]]; then
    echo "Running debug build..."
    cargo build
else
    echo "Running release build..."
    cargo build --release
fi

echo ""
echo "Build finished successfully!"
read -p "Press Enter to exit..."