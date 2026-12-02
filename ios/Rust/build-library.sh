#!/bin/bash
set -euo pipefail

export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! command -v cargo >/dev/null; then
    echo "error: Cargo is required. Install Rust with rustup before building QueueDemo."
    exit 1
fi

cd "$SRCROOT/.."
export CARGO_TARGET_DIR="$TARGET_TEMP_DIR/rust-build"
# Cargo compiles procedural macros and build scripts for macOS.
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
libraries=()
for arch in $ARCHS; do
    case "$PLATFORM_NAME:$arch" in
        iphoneos:arm64) target=aarch64-apple-ios ;;
        iphonesimulator:arm64) target=aarch64-apple-ios-sim ;;
        iphonesimulator:x86_64) target=x86_64-apple-ios ;;
        *)
            echo "error: Unsupported Rust build platform: $PLATFORM_NAME/$arch"
            exit 1
            ;;
    esac
    if ! rustup target list --installed | grep -Fxq "$target"; then
        echo "error: Install the Rust target with: rustup target add $target"
        exit 1
    fi
    cargo build --lib --release --locked --target "$target"
    libraries+=("$CARGO_TARGET_DIR/$target/release/libstudent_services_queue_simulation.a")
done

xcrun lipo -create "${libraries[@]}" -output "$SCRIPT_OUTPUT_FILE_0"
