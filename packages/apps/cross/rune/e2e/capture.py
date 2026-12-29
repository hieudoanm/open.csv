#!/usr/bin/env python3
"""End-to-end capture for OpenCSV.

Runs the debug binary headlessly — Rune's ``--snap`` renders the view tree
offscreen to PNG at a virtual timestamp, so no window, no Screen Recording
permission, and no real display are needed. Theme is forced with
RUNE_THEME=light|dark (see src/state.rs ThemeMode).

    python3 e2e/capture.py

Scenarios:
    01-untitled   empty sheet
    02-csv        e2e/fixtures/people.csv opened at launch (positional arg)

Output: e2e/screenshots/{light,dark}/NN-name.png
"""

import argparse
import os
import subprocess
import sys
from pathlib import Path

APP_DIR = Path(__file__).resolve().parent.parent
E2E_DIR = Path(__file__).resolve().parent
SHOTS = E2E_DIR / "screenshots"
FIXTURE = E2E_DIR / "fixtures" / "people.csv"
DEFAULT_BINARY = APP_DIR / "target" / "debug" / "open-csv-sheet"

SCENARIOS = [
    ("01-untitled", []),
    ("02-csv", [str(FIXTURE)]),
]

SIZE = "1100x700"  # AppSpec window size (main.rs)
SCALE = "2"
AT = "2"


def run_scenario(binary: Path, theme: str, name: str, app_args: list[str]) -> bool:
    env = dict(os.environ)
    env["RUNE_THEME"] = theme
    out = SHOTS / theme / f"{name}.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        str(binary),
        "--snap", str(out),
        "--at", AT,
        "--size", SIZE,
        "--scale", SCALE,
        *app_args,
    ]
    proc = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=120)
    if proc.returncode != 0 or not out.exists():
        print(f"FAIL {theme}/{name}: rc={proc.returncode}\n{proc.stderr[-800:]}")
        return False
    print(f"shot {out}")
    return True


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--theme", choices=["light", "dark", "both"], default="both")
    ap.add_argument("--scenario", help="run scenarios whose name starts with this")
    args = ap.parse_args()

    binary = DEFAULT_BINARY
    if not binary.exists():
        sys.exit(f"error: no binary at {binary}; run `cargo build` first")

    themes = ["light", "dark"] if args.theme == "both" else [args.theme]
    results = []
    for theme in themes:
        for name, app_args in SCENARIOS:
            if args.scenario and not name.startswith(args.scenario):
                continue
            results.append(run_scenario(binary, theme, name, app_args))

    ok = all(results)
    print(f"\n{'PASS' if ok else 'FAIL'}: {sum(results)}/{len(results)} scenarios")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
