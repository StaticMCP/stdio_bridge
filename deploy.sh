#!/bin/bash

DEFAULT="\033[0m"
RED="\033[0;31m"
GREEN="\033[0;32m"

get_binary_name() {
  case "$1" in
    "x86_64-unknown-linux-gnu")
      echo "staticmcp_stdio_bridge-64bit-linux"
      ;;
    "aarch64-unknown-linux-gnu")
      echo "staticmcp_stdio_bridge-arm64-linux"
      ;;
    "i686-unknown-linux-gnu")
      echo "staticmcp_stdio_bridge-32bit-linux"
      ;;
    "armv7-unknown-linux-gnueabihf")
      echo "staticmcp_stdio_bridge-arm-linux"
      ;;
    "aarch64-apple-darwin")
      echo "staticmcp_stdio_bridge-arm64-macos"
      ;;
    "x86_64-apple-darwin")
      echo "staticmcp_stdio_bridge-64bit-macos"
      ;;
    "x86_64-pc-windows-msvc")
      echo "staticmcp_stdio_bridge-64bit-windows.exe"
      ;;
    *)
      echo "staticmcp_stdio_bridge"
      ;;
  esac
}

targets=(
  "x86_64-unknown-linux-gnu"
  "aarch64-unknown-linux-gnu"
  "i686-unknown-linux-gnu"
  "armv7-unknown-linux-gnueabihf"
  "aarch64-apple-darwin"
  "x86_64-apple-darwin"
  "x86_64-pc-windows-msvc"
)

PACKAGE_NAME=$(grep '^name = ' Cargo.toml | head -1 | sed 's/name = "\(.*\)"/\1/')

echo "Building for all targets..."
echo "Package name: $PACKAGE_NAME"

CONCLUSION="\n\nBuild Summary:\n"

for target in "${targets[@]}"; do
    echo ""
    echo "Building for target: $target"
    
    if cargo build --release --target "$target"; then
        CONCLUSION+="$GREEN""✓""$DEFAULT Build successful for $target\n"
        binary_name=$(get_binary_name "$target")
        
        if [[ "$target" == *"windows"* ]]; then
            source_binary="target/$target/release/$PACKAGE_NAME.exe"
        else
            source_binary="target/$target/release/$PACKAGE_NAME"
        fi
        
        dest_binary="release/$binary_name"
        mkdir -p release
        if cp "$source_binary" "$dest_binary"; then
            CONCLUSION+="$GREEN""✓""$DEFAULT Copied to: release/$binary_name\n"
        else
            CONCLUSION+="$RED""✗""$DEFAULT Failed to copy binary for $target\n"
        fi
    else
        CONCLUSION+="$RED""✗""$DEFAULT Build failed for $target\n"
    fi
done

echo -e "$CONCLUSION"