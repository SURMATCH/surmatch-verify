"""Run a command several times; exit 1 when its median wall time is above a limit.

Usage: check_time.py "<command>" <max_seconds> [runs=5]
"""
import statistics
import subprocess
import sys
import time


def median_seconds(cmd, runs):
    times = []
    for _ in range(runs):
        start = time.perf_counter()
        r = subprocess.run(cmd, shell=True, capture_output=True)
        if r.returncode != 0:
            raise RuntimeError(f"command failed with exit {r.returncode}: {r.stderr.decode()[-300:]}")
        times.append(time.perf_counter() - start)
    return statistics.median(times)


def main(argv):
    if len(argv) not in (2, 3):
        print(__doc__.strip(), file=sys.stderr)
        return 2
    cmd, limit = argv[0], float(argv[1])
    runs = int(argv[2]) if len(argv) == 3 else 5
    try:
        m = median_seconds(cmd, runs)
    except RuntimeError as e:
        print(e, file=sys.stderr)
        return 1
    ok = m <= limit
    print(f"median {m:.3f}s over {runs} runs {'<=' if ok else '>'} {limit}s")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
