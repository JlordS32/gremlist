#!/bin/sh
set -e
cd "$(dirname "$0")/.."
exe=${1:-target/x86_64-pc-windows-gnu/release/gremlist.exe}
out=${2:-Gremlist-Setup.exe}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
makensis -V2 -DVERSION="$version" -DEXE="$(realpath "$exe")" -DOUT="$(realpath -m "$out")" installer/gremlist.nsi
