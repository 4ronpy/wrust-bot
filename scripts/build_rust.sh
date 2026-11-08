#!/bin/sh
set -eu

# Local build hook. Heroku uses the emk/rust buildpack, which reads
# RustConfig and builds automatically during the slug compilation phase.
# This script is only for local development and CI.

cargo build --release --locked

mkdir -p bin
cp -f target/release/rustbot bin/rustbot
chmod +x bin/rustbot
