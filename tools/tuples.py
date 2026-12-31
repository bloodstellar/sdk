"""Writes how several values travel together: python3 -I tools/tuples.py lib/tuples.blood"""

import sys

# as many as the description of a contract has room for
MOST = 12
ASK = "ask: (Ask, u64, u64) -> u64, fill: (Fill, [u8], mut [u64]) -> u64"

out = ["// Written by tools/tuples.py.", "namespace stellar", ""]
for n in range(2, MOST + 1):
  names = [chr(ord("A") + i) for i in range(n)]
  bounds = ", ".join(f"{name}: Value" for name in names)
  out += [
    f"impl<{bounds}> Value for ({', '.join(names)}) {{",
    f"  fn to_val(x: Self, {ASK}) -> Val {{",
    "    let words = [",
    *[f"      x.{i}.to_val(ask, fill).bits," for i in range(n)],
    "    ]",
    "    list(mut words, fill)",
    "  }",
    f"  fn from_val(v: Val, {ASK}) -> Self {{",
    f"    let words: [u64; {n}] = [0; {n}]",
    "    items(v, mut words, fill)",
    "    (",
    *[f"      Value.from_val<{name}>(Val {{ bits: words[{i}] }}, ask, fill)," for i, name in enumerate(names)],
    "    )",
    "  }",
    "  fn fits(v: Val, ask: (Ask, u64, u64) -> u64) -> bool { v.kind() == LARGE_VEC }",
    "  fn is_object() -> bool { true }",
    "  fn describe(mut s: Spec) {",
    f"    s.tuple({n})",
    *[f"    Value.describe<{name}>(mut s)" for name in names],
    "  }",
    "}",
    "",
  ]
out += [
  f"/// Values of the same type, up to {MOST} of them, for `Vec.of`.",
  "pub trait Several<T> {",
  f"  fn together(x: Self, {ASK}) -> Val",
  "}",
  "",
]
for n in range(1, MOST + 1):
  out += [
    f"impl<T: Value> Several<T> for [T; {n}] {{",
    f"  fn together(x: Self, {ASK}) -> Val {{",
    f"    let words = [{', '.join(f'x[{i}].to_val(ask, fill).bits' for i in range(n))}]" if n < 4 else "    let words = [",
    *([] if n < 4 else [*[f"      x[{i}].to_val(ask, fill).bits," for i in range(n)], "    ]"]),
    "    list(mut words, fill)",
    "  }",
    "}",
    "",
  ]
open(sys.argv[1], "w").write("\n".join(out[:-1]) + "\n")
