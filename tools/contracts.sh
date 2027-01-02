#!/bin/sh
# Gets the compiled contracts that the tests and benchmarks use, and checks that each is the one
# they were written for.
set -eu
cd "$(dirname "$0")/.."
from=https://raw.githubusercontent.com/bloodstellar/sdk/8301486104ba30cbc6faec2a5e94f6294370bee3

sum() { if command -v sha256sum > /dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d ' ' -f 1; }

while read -r hash file; do
  if [ -f "$file" ] && [ "$(sum "$file")" = "$hash" ]; then continue; fi
  mkdir -p "$(dirname "$file")"
  curl -fsSL --retry 3 "$from/$file" -o "$file.new"
  if [ "$(sum "$file.new")" != "$hash" ]; then
    rm "$file.new"
    echo "$file is not the file that the tests were written for" >&2
    exit 1
  fi
  mv "$file.new" "$file"
done <<'FILES'
3d82fbbfd95d5b6979c71c19d6994f3d9b1def875dabf16a3c5f6041f4fc2ad6 proof/testdata/official/account.wasm
89fa9ac923eb71f4b6a968ef57c157656465d2efdfbaa2bcc566b32d18d87cd2 proof/testdata/official/counter.wasm
039360d810221c6bbc33bfbc1c7932f1796611a359e064422161f5ca35ca10fa proof/testdata/official/exercise.wasm
9ef8282cdfac4dbb34847bb9e428b163fa5156c9a1d6aefc974ae2fbf7afd396 proof/testdata/official/pool.wasm
ef4a54d3726da02c5dbd8b713b55a3b81d9c4668042352ae8cf9170c747faa6d proof/testdata/official/token.wasm
a5136b3fcf98e0e7ebdbc844f785f57cd68eb085838d9f1d75d21317ae51ace5 proof/testdata/official/tour.wasm
FILES
