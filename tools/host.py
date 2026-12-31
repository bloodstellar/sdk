"""Writes the functions of Stellar's contract host as Blood.

usage: host.py env.json host.blood crypto.blood known.blood

env.json is the interface file inside the official soroban-env-common crate.
"""

import json
import sys
import textwrap

# slices in the place of positions in memory. `names` is a list as `name_list` in the
# derives writes it, with where each name is at its start. The program that finishes a
# contract makes the official arguments of them.
MEMORY = {
  "log_from_linear_memory": ["msg: [u8]", "vals: [u64]"],
  "map_new_from_linear_memory": ["vals: [u64]", "names: [u8]"],
  "map_unpack_to_linear_memory": ["m: u64", "mut vals: [u64]", "names: [u8]"],
  "sparse_map_new_from_linear_memory": ["vals: [u64]", "names: [u8]"],
  "sparse_map_unpack_to_linear_memory": ["m: u64", "mut vals: [u64]", "names: [u8]"],
  "vec_new_from_linear_memory": ["vals: [u64]"],
  "vec_unpack_to_linear_memory": ["v: u64", "mut vals: [u64]"],
  "bytes_copy_to_linear_memory": ["b: u64", "b_pos: u64", "mut out: [u8]"],
  "bytes_copy_from_linear_memory": ["b: u64", "b_pos: u64", "bytes: [u8]"],
  "bytes_new_from_linear_memory": ["bytes: [u8]"],
  "string_copy_to_linear_memory": ["s: u64", "s_pos: u64", "mut out: [u8]"],
  "symbol_copy_to_linear_memory": ["s: u64", "s_pos: u64", "mut out: [u8]"],
  "string_new_from_linear_memory": ["bytes: [u8]"],
  "symbol_new_from_linear_memory": ["bytes: [u8]"],
  "symbol_index_in_linear_memory": ["sym: u64", "count: u64", "names: [u8]"],
}
NAMES = {"map": "m", "vec": "v", "str": "s"}
# what a contract does with values of its own, and not with the ledger or with others
VALUES = {
  "context": {"log_from_linear_memory", "obj_cmp", "fail_with_error"},
  "address": {
    "strkey_to_address", "address_to_strkey", "get_address_from_muxed_address",
    "get_id_from_muxed_address", "strkey_to_muxed_address", "muxed_address_to_strkey",
  },
  "int": None,
  "map": None,
  "vec": None,
  "buf": None,
}


def curve(name, g1, g2):
  """What the host does with a curve that has pairings: name, arguments, result, words."""
  one = {"point": g1}
  table = {
    f"{name}_g1_add": ({"a": g1, "b": g1}, g1, "The sum of two points of G1."),
    f"{name}_g1_mul": ({"point": g1, "times": "U256"}, g1, "A point of G1, added to itself so many times."),
    f"{name}_g1_msm": (
      {"points": f"Vec<{g1}>", "times": "Vec<U256>"}, g1,
      "The sum of many points of G1, each as many times as the number at the same place says.",
    ),
    f"{name}_g1_is_on_curve": (one, "bool", "Whether two numbers are a point on the curve at all."),
    f"{name}_multi_pairing_check": (
      {"left": f"Vec<{g1}>", "right": f"Vec<{g2}>"}, "bool",
      "Whether the pairings of all points, each on the left with the one at the same place on the right, multiply to 1. "
      "This is what checking a proof ends in.",
    ),
  }
  number = "modulo the order of the group"
  for op, words in [("add", "The sum of two numbers"), ("sub", "The difference of two numbers"), ("mul", "The product of two numbers")]:
    table[f"{name}_fr_{op}"] = ({"a": "U256", "b": "U256"}, "U256", f"{words}, {number}.")
  table[f"{name}_fr_pow"] = ({"a": "U256", "times": "u64"}, "U256", f"A number multiplied with itself so many times, {number}.")
  table[f"{name}_fr_inv"] = ({"a": "U256"}, "U256", f"The number that gives 1 when it is multiplied with `a`, {number}.")
  return table


G1, G2 = "Bytes96", "Bytes192"
SUBGROUP = (
  "Whether a point on the curve is in {}, the group that pairings work with. Only adding takes points outside of it, and "
  "all other functions stop the contract."
)
MAPPED = "The point on the curve that stands for {}. It is almost never in {}, and then only adding takes it."
HASHED = (
  "Hashes a message to a point of {}, by RFC 9380. `tag` is a text of 1 to 255 bytes that only this application uses, "
  "so that a hash is worth nothing in another one."
)
POSEIDON = {"input": "Vec<U256>", "field": "Symbol", "width": "u32", "power": "u32", "full_rounds": "u32", "partial_rounds": "u32"}
POSEIDON_WORDS = (
  "The {} permutation, a hash that is cheap to prove. `field` is `BLS12_381` or `BN254`. The parameters have to be those "
  "of the proof: {}, and a list of numbers to add in each round."
)
ECDSA = "Hash the message in the contract: whoever may choose the hash can make up a signature."


def lattice(level, key, signature):
  return (
    {"key": "Bytes", "message": "Bytes", "signature": "Bytes", "context": "Bytes"}, None,
    f"Stops the contract unless `signature` is right, by ML-DSA-{level} of FIPS 204, which quantum computers cannot break as "
    f"far as is known. A key has {key} bytes and a signature {signature}. `context`, up to 255 bytes, has to be the one that "
    "was signed with, and is empty most of the time.",
  )


CRYPTO = {
  "compute_hash_sha256": ({"data": "Bytes"}, "Bytes32", "The sha256 hash."),
  "compute_hash_keccak256": ({"data": "Bytes"}, "Bytes32", "The keccak256 hash, which Ethereum uses."),
  "verify_sig_ed25519": (
    {"key": "Bytes32", "message": "Bytes", "signature": "Bytes64"}, None,
    "Stops the contract unless `signature` is right. Accounts of the ledger sign like this.",
  ),
  "recover_key_ecdsa_secp256k1": (
    {"hash": "Bytes32", "signature": "Bytes64", "recovery_id": "u32"}, "Bytes65",
    f"The key with which a hash was signed, as Ethereum does it. `recovery_id` is from 0 to 3. {ECDSA}",
  ),
  "verify_sig_ecdsa_secp256r1": (
    {"key": "Bytes65", "hash": "Bytes32", "signature": "Bytes64"}, None,
    f"Stops the contract unless `signature` is right. Passkeys sign like this. {ECDSA}",
  ),
  **curve("bls12_381", G1, G2),
  "bls12_381_check_g1_is_in_subgroup": ({"point": G1}, "bool", SUBGROUP.format("G1")),
  "bls12_381_map_fp_to_g1": ({"number": "Bytes48"}, G1, MAPPED.format("a number", "G1")),
  "bls12_381_hash_to_g1": ({"message": "Bytes", "tag": "Bytes"}, G1, HASHED.format("G1")),
  "bls12_381_check_g2_is_in_subgroup": ({"point": G2}, "bool", SUBGROUP.format("G2")),
  "bls12_381_g2_add": ({"a": G2, "b": G2}, G2, "The sum of two points of G2."),
  "bls12_381_g2_mul": ({"point": G2, "times": "U256"}, G2, "A point of G2, added to itself so many times."),
  "bls12_381_g2_msm": (
    {"points": f"Vec<{G2}>", "times": "Vec<U256>"}, G2,
    "The sum of many points of G2, each as many times as the number at the same place says.",
  ),
  "bls12_381_g2_is_on_curve": ({"point": G2}, "bool", "Whether two pairs of numbers are a point on the curve at all."),
  "bls12_381_map_fp2_to_g2": ({"pair": "Bytes96"}, G2, MAPPED.format("a pair of numbers", "G2")),
  "bls12_381_hash_to_g2": ({"message": "Bytes", "tag": "Bytes"}, G2, HASHED.format("G2")),
  **curve("bn254", "Bytes64", "Bytes128"),
  "poseidon_permutation": (
    {**POSEIDON, "matrix": "Vec<Vec<U256>>", "constants": "Vec<Vec<U256>>"}, "Vec<U256>",
    POSEIDON_WORDS.format("Poseidon", "how many numbers there are, the power, the rounds, a matrix"),
  ),
  "poseidon2_permutation": (
    {**POSEIDON, "diagonal": "Vec<U256>", "constants": "Vec<Vec<U256>>"}, "Vec<U256>",
    POSEIDON_WORDS.format("Poseidon2", "how many numbers there are, the power, the rounds, the diagonal of the inner matrix less 1"),
  ),
  "verify_sig_ml_dsa_44": lattice(44, 1312, 2420),
  "verify_sig_ml_dsa_65": lattice(65, 1952, 3309),
  "verify_sig_ml_dsa_87": lattice(87, 2592, 4627),
}
SHORT = {
  "compute_hash_sha256": "sha256",
  "compute_hash_keccak256": "keccak256",
  "verify_sig_ed25519": "verify_ed25519",
  "recover_key_ecdsa_secp256k1": "recover_secp256k1",
  "verify_sig_ecdsa_secp256r1": "verify_secp256r1",
  "verify_sig_ml_dsa_44": "verify_ml_dsa_44",
  "verify_sig_ml_dsa_65": "verify_ml_dsa_65",
  "verify_sig_ml_dsa_87": "verify_ml_dsa_87",
}
WRITTEN = """// Written by tools/host.py from the interface file inside the official
// soroban-env-common crate, version 30.0.0.
namespace stellar.sdk
"""


def doc(text, since):
  if since:
    text += f" Since version {since}."
  return "".join(f"  /// {line}\n" for line in textwrap.wrap(text, 94, break_on_hyphens=False))


def crypto(functions):
  service, layer = "", ""
  for function in functions:
    given, back, text = CRYPTO[function["name"]]
    assert len(given) == len(function["args"]), function["name"]
    name = SHORT.get(function["name"], function["name"])
    signature = f"fn {name}({', '.join(f'{n}: {t}' for n, t in given.items())})" + (f" -> {back}" if back else "")
    service += f"\n{doc(text, function.get('min_supported_protocol'))}  {signature}\n"
    args = ", ".join(
      f"small_u32({n})" if t == "u32" else f"val({n}).bits" if t == "u64" else f"{n}.val.bits" for n, t in given.items()
    )
    call = f"Host.{function['name']}({args})"
    if back is None:
      body = f"let _ = {call}"
    elif back == "bool":
      body = f"{call} == TRUE"
    elif back == "U256":
      body = f"U256 {{ val: Val {{ bits: {call} }} }}"
    else:
      body = f"{back.split('<')[0]} {{ val: Val {{ bits: {call} }} }}"
    layer += f"\n  {signature} {{ {body} }}\n"
  return f"""{WRITTEN}
/// Hashes, signatures, and the curves of proofs.
///
/// Numbers are written with the largest byte first. A point is its x and then its y,
/// without compression, and for G2 both are pairs with the imaginary part first. A
/// function that is given something that is no key, point or number of the right form stops
/// the contract.
pub service Crypto {{{service}}}

pub layer Crypto.Live: Crypto needs {{ Host, Env }} {{{layer}}}
"""


def params(function):
  if function["name"] in MEMORY:
    return MEMORY[function["name"]]
  return [
    f"{NAMES.get(a['name'], a['name'])}: {'i64' if a['type'] == 'i64' else 'u64'}"
    for a in function["args"]
  ]


def result(function):
  return "i64" if function["return"] == "i64" else "u64"


def main(source, target, crypto_target, known_target):
  with open(source) as file:
    modules = json.load(file)["modules"]
  host, service, layer = "", "", ""
  for module in modules:
    if module["name"] == "test":
      continue
    for function in module["functions"]:
      name = function["name"]
      given = params(function)
      signature = f"fn {name}({', '.join(given)}) -> {result(function)}"
      host += f"  {signature} = \"stellar_{module['export']}_{function['export']}\"\n"
      if module["name"] not in VALUES:
        continue
      if VALUES[module["name"]] is not None and name not in VALUES[module["name"]]:
        continue
      service += f"  {signature}\n"
      args = ", ".join(("mut " if p.startswith("mut ") else "") + p.removeprefix("mut ").split(":")[0] for p in given)
      layer += f"  {signature} {{ Host.{name}({args}) }}\n"
  with open(target, "w") as file:
    file.write(f"""{WRITTEN}
/// Everything that a contract can ask of its host, by the official names.
/// Contracts use it through the services below.
pub extern service Host {{
  /// Keeps a part of the description of the contract in its file. The program
  /// that finishes the file takes it out again.
  fn describe(entry: [u8]) -> u64 = "stellar_describe"

{host}}}

/// What the host does with values: numbers, texts, bytes, lists and maps, which can be
/// made, read and compared, but not kept. The types of this library are the comfortable
/// way to it.
///
/// The names are those of the official interface, in which each function is explained.
/// Where that one takes a position in memory, this one takes a slice.
pub service Env {{
  /// Keeps a part of the description of the contract in its file.
  fn describe(entry: [u8])
{service}}}

pub layer Env.Live: Env needs {{ Host }} {{
  fn describe(entry: [u8]) {{ let _ = Host.describe(entry) }}
{layer}}}
""")
  with open(crypto_target, "w") as file:
    file.write(crypto(next(m["functions"] for m in modules if m["name"] == "crypto")))
  with open(known_target, "w") as file:
    file.write(known(modules))


def known(modules):
  """The versions of the protocol that functions came with, if it was not the first."""
  versions = {}
  for module in modules:
    for function in module["functions"]:
      since = function.get("min_supported_protocol")
      if since and module["name"] != "test":
        versions.setdefault(since, []).append(f'"{module["export"]}.{function["export"]}"')
  arms = "".join(
    textwrap.fill(" | ".join(names), 104, initial_indent="    ", subsequent_indent="    ", break_long_words=False)
    + f" => {since},\n"
    for since, names in sorted(versions.items())
  )
  return f"""{WRITTEN.replace("namespace stellar", "namespace stellar.wasm")}
/// The version of the protocol that a function of the host came with.
fn known_since(name: str) -> u32 {{
  match name {{
{arms}    _ => FIRST_PROTOCOL,
  }}
}}
"""


main(*sys.argv[1:])
