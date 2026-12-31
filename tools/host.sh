#!/bin/sh
# Builds the libraries that contracts run with, from the release of core that this repository uses,
# and prints the folder where the linker has to look for them. It needs git and Rust.
#
#   export LIBRARY_PATH=$(sh tools/host.sh)
set -eu
cd "$(dirname "$0")/.."
url=$(sed -n 's/.*name: "stellar.host".*url: "\([^"]*\)".*/\1/p' testing/package.blood)
tag=$(sed -n 's/.*name: "stellar.host".*tag: "\([^"]*\)".*/\1/p' testing/package.blood)
core=$PWD/out/core-$tag
[ -d "$core" ] || git -c advice.detachedHead=false clone -q --depth 1 --branch "$tag" "$url" "$core" >&2
sh "$core/host/native/build.sh" >&2
echo "$core/host/native/target/release"
