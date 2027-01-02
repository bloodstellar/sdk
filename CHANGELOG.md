# Changelog

## Unreleased

- The contracts in Rust that the tests compare with are not in the repository any more in compiled form. `sh tools/contracts.sh` gets them and checks their hashes. The sources are in `bench/contracts`.

## 0.3.0 (2027-01-01)

For core 0.3.0, and still for Blood 0.0.30 and the versions 20 to 30 of the Stellar protocol. To move to it, change the tags in your `package.blood`, take out what is named below, and run `blood pkg update`.

- Tests and the sandbox run contracts with `stellar.machine`, which is written in Blood. Rust is not needed any more, and neither are `tools/host.sh` and `LIBRARY_PATH`. In your `package.blood`, take out the grant for `stellar.host` and the `allow_ffi` of `stellar.testing`.

## 0.2.0 (2027-01-01)

For Blood 0.0.30 and core 0.2.0, and still the versions 20 to 30 of the Stellar protocol. To move to it, change the tags in your `package.blood` and `toolchain` to `0.0.30`, run `blood pkg update`, and build the contract host again with `sh tools/host.sh`.

- `contract new NAME` starts a project with a contract and a test for it.
- `contract build` and the tests use the version of Blood that your project names, also when the one you have by default is another.

## 0.1.0 (2026-12-31)

First release, for Blood 0.0.28 and the versions 20 to 30 of the Stellar protocol.
