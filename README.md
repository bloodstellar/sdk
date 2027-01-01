<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/bloodstellar/.github/main/brand/logo-dark.svg">
    <img alt="Blood Stellar" src="https://raw.githubusercontent.com/bloodstellar/.github/main/brand/logo.svg" width="420">
  </picture>
</p>

# sdk

Write, test and deploy Stellar smart contracts in [Blood](https://github.com/anomalyco/blood).

[![CI](https://github.com/bloodstellar/sdk/actions/workflows/ci.yml/badge.svg)](https://github.com/bloodstellar/sdk/actions/workflows/ci.yml)

> [!WARNING]
> For test networks only. Blood is pre-alpha, and nobody has audited this library or the contracts in it.

```blood
@derive(stellar.sdk.Contract)
pub service Counter {
  /// Adds one, and says how many there are by now.
  fn increment() -> u32
}

const COUNT: stellar.sdk.Item<u32> = stellar.sdk.Item.instance("COUNT")

pub layer Counter.Live: Counter needs { stellar.sdk.Env, stellar.sdk.Storage } {
  fn increment() -> u32 {
    let count = (COUNT.get() ?? 0) + 1
    COUNT.put(count)
    count
  }
}
```

What a contract `needs` is all that it can do. This one can store things, but could not ask for a signature or call another contract. To those who call it, it is a contract like any other: names, types, events and errors have the same form as with the official SDK for Rust.

The whole file is [examples/counter/main.blood](examples/counter/main.blood).

## Get started

You need [Blood](https://github.com/anomalyco/blood) 0.0.30, `wasm-ld` from [LLD](https://lld.llvm.org) 23 or newer, and Rust, which builds the official contract host once for the tests.

```sh
git clone https://github.com/bloodstellar/sdk && cd sdk
export LIBRARY_PATH=$(sh tools/host.sh)
blood test counter
blood build contract.main -o out/contract
out/contract build counter
```

`out/contract new hello` starts a project of your own in the folder `hello`, with a contract and a test. [Your first contract](https://github.com/bloodstellar/docs/blob/main/sdk/first-contract.md) takes it to testnet.

## What is in it

| Folder | What it does |
|---|---|
| `lib` | `stellar.sdk`, the library for contracts |
| `testing` | Tests with a network in memory, on the official contract host |
| `tool` | The program `contract`: builds, deploys and calls contracts, and shows what others offer |
| `sandbox` | A network of your own on `localhost:8000`, for the official tools too |
| `client` | Calls contracts from a program |
| `wasm`, `build` | Turn the output of the compiler into the file of a contract |
| `examples` | A counter, a [SEP-41](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md) token, a pool that changes one token for another, and an account with several owners |

## What it costs

The same contracts in Blood and in Rust, built with `soroban-sdk` 30.1.0 and its optimizer, at the prices of mainnet:

| Contract | Bytes, Blood | Rust | Lumens to put it on the ledger, Blood | Rust |
|---|---|---|---|---|
| counter | 498 | 726 | 1.62 | 1.79 |
| token | 6,250 | 7,062 | 8.19 | 9.95 |
| pool | 8,623 | 9,357 | 11.50 | 13.63 |
| account | 5,279 | 6,681 | 5.65 | 6.81 |

A call costs nearly the same in both. [Costs](https://github.com/bloodstellar/docs/blob/main/sdk/costs.md) says where the difference comes from.

## How it is checked

- Each example has a twin in Rust. The tests make the same calls to both, planned and random ones, and compare answers, events and errors.
- `bench/local.sh` takes contracts through their lives with the official `stellar` program.
- The counter, the token and the pool were deployed to testnet and used there.

## Versions

| Release | Blood | core | Stellar protocol |
|---|---|---|---|
| 0.2.0 | 0.0.30 | 0.2.0 | 20 to 30 |
| 0.1.0 | 0.0.28 | 0.1.0 | 20 to 30 |

Until 1.0, a new minor version may break your contracts' source, but never one that is already on a network. [Versions](https://github.com/bloodstellar/docs/blob/main/versions.md) has the rules.

## Contributing

Read [CONTRIBUTING](https://github.com/bloodstellar/.github/blob/main/CONTRIBUTING.md). Report security problems [in private](https://github.com/bloodstellar/sdk/security/advisories/new).

## License

[Apache 2.0](LICENSE). Blood Stellar is an independent project. It is not affiliated with or endorsed by the Stellar Development Foundation or the makers of Blood.
