"""Writes the settings that a network has for contracts as Blood.

usage: settings.py RPC_URL settings.blood

Needs the official `stellar` command to read the entries.
"""

import base64
import datetime
import json
import struct
import subprocess
import sys
import textwrap

CONFIG_SETTING = 8
# not the ones that only say how far something is, and not the frozen entries of others
WANTED = {
  0: ("contract_max_size_bytes", "ContractMaxSizeBytes"),
  1: ("contract_compute_v0", "ContractComputeV0"),
  2: ("contract_ledger_cost_v0", "ContractLedgerCostV0"),
  3: ("contract_historical_data_v0", "ContractHistoricalDataV0"),
  4: ("contract_events_v0", "ContractEventsV0"),
  5: ("contract_bandwidth_v0", "ContractBandwidthV0"),
  6: ("contract_cost_params_cpu_instructions", "ContractCostParamsCpuInstructions"),
  7: ("contract_cost_params_memory_bytes", "ContractCostParamsMemoryBytes"),
  8: ("contract_data_key_size_bytes", "ContractDataKeySizeBytes"),
  9: ("contract_data_entry_size_bytes", "ContractDataEntrySizeBytes"),
  10: ("state_archival", "StateArchival"),
  12: ("live_soroban_state_size_window", "LiveSorobanStateSizeWindow"),
  15: ("contract_ledger_cost_ext_v0", "ContractLedgerCostExtV0"),
}
STRUCTS = {"StateArchival": "StateArchivalSettings"}


def run(command, data):
  return subprocess.run(command, input=data, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, check=True).stdout


def fetch(url):
  keys = [base64.b64encode(struct.pack(">ii", CONFIG_SETTING, n)).decode() for n in WANTED]
  body = {"jsonrpc": "2.0", "id": 1, "method": "getLedgerEntries", "params": {"keys": keys}}
  answer = json.loads(run(
    ["curl", "-fsS", "--retry", "3", "-H", "Content-Type: application/json", "--data-binary", "@-", url],
    json.dumps(body).encode(),
  ))
  settings = {}
  for entry in answer["result"]["entries"]:
    command = ["stellar", "xdr", "decode", "--type", "LedgerEntryData", "--input", "single-base64", "--output", "json"]
    settings.update(json.loads(run(command, entry["xdr"].encode()))["config_setting"])
  return answer["result"]["latestLedger"], settings


def number(text):
  sign, digits = ("-", str(text)[1:]) if str(text).startswith("-") else ("", str(text))
  return sign + (f"{int(digits):_}" if len(digits) > 4 else digits)


def arm(value, case):
  if isinstance(value, list) and isinstance(value[0], dict):
    pairs = ", ".join(f"({number(p['const_term'])},~{number(p['linear_term'])})" for p in value)
    lines = textwrap.fill(pairs, 104, initial_indent="      ", subsequent_indent="      ").replace("~", " ")
    return f"    .{case}(prices([\n{lines},\n    ])),\n"
  if isinstance(value, list):
    items = ", ".join(number(x) for x in value)
    return f"    .{case}([\n{textwrap.fill(items, 104, initial_indent='      ', subsequent_indent='      ')},\n    ]),\n"
  if isinstance(value, dict):
    name = STRUCTS.get(case, f"ConfigSetting{case}")
    fields = "".join(f"      {k}: {number(v)},\n" for k, v in value.items())
    return f"    .{case}(stellar.xdr.{name} {{\n{fields}    }}),\n"
  return f"    .{case}({number(value)}),\n"


def main(url, target):
  ledger, settings = fetch(url)
  arms = "".join(arm(settings[name], case) for name, case in WANTED.values())
  with open(target, "w") as file:
    file.write(f"""// Written by tools/settings.py from the ledger of the public network.
namespace stellar.sandbox

/// What the public network asks of contracts and lets them do, as of ledger
/// {number(ledger)}, on {datetime.date.today():%Y-%m-%d}.
fn public_settings() -> Vec<stellar.xdr.ConfigSettingEntry> {{
  [
{arms}  ]
}}

fn prices(terms: [(i64, i64)]) -> Vec<stellar.xdr.ContractCostParamEntry> {{
  [
    stellar.xdr.ContractCostParamEntry {{ ext: .V0, const_term: once, linear_term: each }} for (once, each) in terms
  ]
}}
""")


main(*sys.argv[1:])
