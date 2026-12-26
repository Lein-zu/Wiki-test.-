#!/usr/bin/env python3
"""Parse the preserved GitHub Actions chronology_scale log into CSV.

Usage:
  python tools/collect_chronology_ci.py path/to/job-log.txt perf-data/chronology.csv
The log is downloaded with GitHub Actions job logs for run 51864271984.
"""
import csv, re, sys
from pathlib import Path

pattern = re.compile(
    r"(?P<events>\d+) events, (?P<docs>\d+) docs, validation "
    r"(?P<validation>[\d.]+)(?P<vunit>ms|s), index "
    r"(?P<index>[\d.]+)(?P<iunit>ms|s), 1000 queries "
    r"(?P<query>[\d.]+)(?P<qunit>ms|µs|us), 200 atlas dates "
    r"(?P<atlas>[\d.]+)(?P<aunit>ms|s)"
)
def ms(v,u):
    return float(v)*({"ms":1,"s":1000,"µs":.001,"us":.001}[u])
def main():
    if len(sys.argv)!=3: raise SystemExit(__doc__)
    text=Path(sys.argv[1]).read_text(errors="replace")
    rows=[]
    profile="debug"
    for line in text.splitlines():
        if "cargo test --locked --release" in line: profile="release"
        m=pattern.search(line)
        if m:
            d=m.groupdict()
            rows.append({"profile":profile,"events":int(d["events"]),"documents":int(d["docs"]),
              "validate_ms":ms(d["validation"],d["vunit"]),"index_ms":ms(d["index"],d["iunit"]),
              "queries_1000_ms":ms(d["query"],d["qunit"]),"atlas_dates_200_ms":ms(d["atlas"],d["aunit"])})
    if len(rows)!=6: raise SystemExit(f"Expected 6 workload rows, found {len(rows)}")
    with Path(sys.argv[2]).open("w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=rows[0].keys());w.writeheader();w.writerows(rows)
if __name__=="__main__":main()
