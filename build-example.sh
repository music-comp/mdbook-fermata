#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PATH="$PWD/.tools/bin:$PWD/target/debug:$PATH"
mdbook --version
cargo build --locked
cargo run --locked --example partials
mdbook build example
