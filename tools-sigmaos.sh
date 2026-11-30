#!/bin/bash
# tools-sigmaos.sh - SigmaOS interconnect script for SigmaOS-pacstrap

set -euo pipefail

# Build the component
build() {
    cargo build --release
}

# Run tests
test() {
    cargo test
}

# Install to system
install() {
    cargo install --path .
}

# Run the component
run() {
    cargo run -- "$@"
}

# Clean build artifacts
clean() {
    cargo clean
}

# Main
case "${1:-}" in
    build) build ;;
    test) test ;;
    install) install ;;
    run) shift; run "$@" ;;
    clean) clean ;;
    *)
        echo "usage: $0 {build|test|install|run|clean}"
        exit 1
        ;;
esac
