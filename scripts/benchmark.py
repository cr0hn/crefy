#!/usr/bin/env python3
"""Generate a reproducible local site and measure a single crefy process."""

import argparse
import json
from pathlib import Path
import resource
import subprocess
import sys
import tempfile
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=Path("target/release/crefy"))
    parser.add_argument("--pages", type=int, default=10000)
    parser.add_argument("--links-per-page", type=int, default=4)
    args = parser.parse_args()
    if args.pages < 1 or args.links_per_page < 0:
        parser.error("pages must be positive and links-per-page nonnegative")
    binary = args.binary.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="crefy-benchmark-") as temporary:
        root = Path(temporary)
        link_count = 0
        for index in range(args.pages):
            directory = root / str(index)
            directory.mkdir()
            targets = range(index + 1, min(args.pages, index + args.links_per_page + 1))
            links = [f'<a href="/{target}/">Next</a>' for target in targets]
            link_count += len(links)
            (directory / "index.html").write_text("<!doctype html>" + "".join(links), encoding="utf-8")
        start = time.perf_counter()
        process = subprocess.run([str(binary), str(root)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
        elapsed = time.perf_counter() - start
        if process.returncode == 0:
            report = json.loads(process.stdout)
            if report["pages"] != args.pages or report["links"] != link_count:
                raise RuntimeError("The report counts do not match the generated site")
        usage = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        peak_bytes = usage if sys.platform == "darwin" else usage * 1024
        print(json.dumps({"pages": args.pages, "links": link_count, "seconds": round(elapsed, 3), "peak_memory_bytes": peak_bytes, "exit_code": process.returncode, "platform": sys.platform}, indent=2))
        if process.returncode:
            sys.stderr.buffer.write(process.stderr)
        return process.returncode


if __name__ == "__main__":
    raise SystemExit(main())
