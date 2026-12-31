#!/bin/sh
# Takes contracts through their lives on a network on this computer, with the official
# `stellar` program, and stops at the first answer that is not the right one. It needs
# out/sandbox, out/contracts/counter.wasm and out/contracts/token.wasm. The token needs
# version 28 or later.
# usage: local.sh [PORT [VERSION]]
set -eu

port=${1:-8070}
home=$(mktemp -d)
out/sandbox "$port" "${2:-30}" 2>"$home/said" &
server=$!
end() {
  code=$?
  kill $server 2>/dev/null || true
  wait $server 2>/dev/null || true
  [ $code = 0 ] || tail -n 5 "$home/said"
  rm -r "$home"
  exit $code
}
trap end EXIT

until grep -q "is at" "$home/said"; do kill -0 $server 2>/dev/null; sleep 0.05; done
url=http://localhost:$port

export STELLAR_RPC_URL=$url/rpc
export STELLAR_NETWORK_PASSPHRASE='Standalone Network ; February 2017'
use() { stellar --config-dir "$home" "$@" 2>"$home/said"; }
call() { id=$1 by=$2; shift 2; use contract invoke --id "$id" --source "$by" -- "$@"; }
same() {
  [ "$2" = "$3" ] || { echo "$1: $2, and not $3"; exit 1; }
  echo "$1: $2"
}

for name in anna ben; do
  use keys generate "$name"
  curl -fsS -o "$home/answer" "$url/friendbot?addr=$(use keys address "$name")"
done

counter=$(use contract deploy --wasm out/contracts/counter.wasm --source anna)
same "the counter counts" "$(call "$counter" anna increment)" 1
same "and counts on" "$(call "$counter" ben increment)" 2

token=$(use contract deploy --wasm out/contracts/token.wasm --source anna -- --minter anna --decimals 7 --name Coin --symbol COIN)
call "$token" anna mint --to anna --amount 1000 >"$home/answer"
call "$token" anna transfer --from anna --to ben --amount 300 >"$home/answer"
same "ben gets coins from anna" "$(call "$token" ben balance --id ben)" '"300"'
call "$token" ben transfer --from ben --to anna --amount 301 && { echo "ben gave more than that"; exit 1; }
same "and cannot give more than that" "$(grep -o 'Error(Contract, #[0-9]*)' "$home/said" | head -n 1)" 'Error(Contract, #2)'

lumens=$(use contract asset deploy --asset native --source anna)
same "lumens have a contract" "$(call "$lumens" anna decimals)" 7
use tx new payment --source-account anna --destination ben --amount 70000000 >"$home/answer"
same "and tell of payments without it" "$(use events --start-ledger 2 --count 1000 --id "$lumens" --output pretty | grep -c 'amount: "70000000"')" 1

curl -fsS -o "$home/answer" -X POST "$url/wait?ledgers=2200000"
use contract extend --id "$counter" --ledgers-to-extend 1000 --source anna && { echo "nobody paid for the counter, and it is still there"; exit 1; }
same "after four months the counter comes back" "$(call "$counter" anna increment)" 3
