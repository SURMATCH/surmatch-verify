"""Coverage gate for [auto] DoD items. Exit 0 if line coverage >= --min.

Usage: check_coverage.py REPORT [--min 90]
Reads (auto-detected): coverage.py JSON (`coverage json`), Istanbul/Jest/Vitest
coverage-summary.json, `cargo llvm-cov --json`, lcov.info, Cobertura XML
(`coverage xml`, pytest-cov, JaCoCo->cobertura, gcovr --xml).
"""
import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def percent(text):
    s = text.lstrip()
    if s.startswith("{"):
        d = json.loads(s)
        if "totals" in d and "percent_covered" in d["totals"]:  # coverage.py
            return float(d["totals"]["percent_covered"])
        if "total" in d:  # istanbul summary
            return float(d["total"]["lines"]["pct"])
        if "data" in d:  # cargo llvm-cov
            return float(d["data"][0]["totals"]["lines"]["percent"])
        raise ValueError("unknown JSON coverage format")
    if s.startswith("<"):
        rate = ET.fromstring(s).get("line-rate")
        if rate is None:
            raise ValueError("XML has no line-rate (expected Cobertura)")
        return 100 * float(rate)
    lf = sum(int(x) for x in re.findall(r"^LF:(\d+)", s, re.M))
    lh = sum(int(x) for x in re.findall(r"^LH:(\d+)", s, re.M))
    if lf:
        return 100 * lh / lf
    raise ValueError("unknown coverage format")


def main(argv):
    args = list(argv)
    minimum = 90.0
    if "--min" in args:
        i = args.index("--min")
        minimum = float(args[i + 1])
        del args[i : i + 2]
    if len(args) != 1:
        print(__doc__)
        return 2
    try:
        got = percent(Path(args[0]).read_text())
    except (OSError, ValueError, KeyError, IndexError, ET.ParseError) as e:
        print(f"{args[0]}: cannot read coverage: {e}")
        return 2
    ok = got >= minimum
    print(f"line coverage {got:.2f}% {'>=' if ok else '<'} {minimum:g}%")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
