#!/usr/bin/env python3
"""Compare local-link validation and graph analysis on the same generated site."""

import json
import os
from pathlib import Path
import resource
import shutil
import subprocess
import sys
import tempfile
import time


def measure(command):
    start = time.perf_counter()
    process = subprocess.run(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, check=False)
    elapsed = time.perf_counter() - start
    peak = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    peak_bytes = peak if sys.platform == "darwin" else peak * 1024
    return {
        "seconds": round(elapsed, 3),
        "peak_memory_bytes": peak_bytes,
        "exit_code": process.returncode,
        "stderr": process.stderr.decode(errors="replace").strip(),
    }


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "--_measure":
        print(json.dumps(measure(json.loads(sys.argv[2]))))
        return 0

    import argparse

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=Path("target/release/crefy"))
    parser.add_argument("--pages", type=int, default=10000)
    parser.add_argument("--links-per-page", type=int, default=4)
    parser.add_argument("--lychee", default="lychee")
    args = parser.parse_args()
    if args.pages < 1 or args.links_per_page < 0:
        parser.error("pages must be positive and links-per-page nonnegative")
    binary = args.binary.resolve(strict=True)
    lychee = shutil.which(args.lychee)
    if lychee is None:
        parser.error(f"lychee executable not found: {args.lychee}")

    with tempfile.TemporaryDirectory(prefix="crefy-compare-") as temporary:
        root = Path(temporary)
        links = 0
        for index in range(args.pages):
            directory = root / str(index)
            directory.mkdir()
            targets = range(index + 1, min(args.pages, index + args.links_per_page + 1))
            anchors = [f'<a href="/{target}/">Next</a>' for target in targets]
            links += len(anchors)
            (directory / "index.html").write_text(
                "<!doctype html>" + "".join(anchors), encoding="utf-8"
            )

        commands = {
            "crefy": [str(binary), str(root), "--output", os.devnull],
            "lychee": [
                lychee,
                "--offline",
                "--root-dir",
                str(root),
                "--index-files",
                "index.html",
                "--quiet",
                "--output",
                os.devnull,
                str(root),
            ],
        }
        results = {}
        for name, command in commands.items():
            worker = subprocess.run(
                [sys.executable, __file__, "--_measure", json.dumps(command)],
                check=True,
                capture_output=True,
                text=True,
            )
            results[name] = json.loads(worker.stdout)

    report = {
        "pages": args.pages,
        "links": links,
        "fixture": "valid acyclic local HTML; each page links to up to four subsequent pages",
        "results": results,
        "note": "Different checks are performed; these timings are not a performance ranking.",
    }
    print(json.dumps(report, indent=2))
    return 0 if all(row["exit_code"] == 0 for row in results.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())
