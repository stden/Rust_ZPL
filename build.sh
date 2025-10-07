#!/bin/bash
# Build script that overrides global LTO settings
# Usage: ./build.sh [cargo args...]

# Override global RUSTFLAGS to prevent LTO issues with proc-macros
export RUSTFLAGS=""

# Run cargo with provided arguments
cargo "$@"
