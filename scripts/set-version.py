#!/usr/bin/env python3
"""Keep the package version in Cargo.toml and Cargo.lock in sync."""

import argparse
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
VERSION_PATTERN = re.compile(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?\Z")


def update(pattern, text, version, label):
    result, count = pattern.subn(lambda match: f"{match.group(1)}{version}{match.group(2)}", text, count=1)
    if count != 1:
        raise RuntimeError(f"Expected exactly one {label} version entry")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version", nargs="?", help="New semantic version, for example 0.2.0")
    parser.add_argument("--check", action="store_true", help="Fail if Cargo.toml and Cargo.lock differ")
    args = parser.parse_args()
    if args.check == bool(args.version):
        parser.error("provide a version to update, or use --check")

    manifest_path = ROOT / "Cargo.toml"
    lock_path = ROOT / "Cargo.lock"
    manifest = manifest_path.read_text(encoding="utf-8")
    lock = lock_path.read_text(encoding="utf-8")
    manifest_pattern = re.compile(r'(?ms)(^\[package\]\s*.*?^version\s*=\s*")[^"]+("\s*$)')
    lock_pattern = re.compile(r'(?ms)(^\[\[package\]\]\nname\s*=\s*"crefy"\nversion\s*=\s*")[^"]+("\s*$)')

    if args.check:
        manifest_match = manifest_pattern.search(manifest)
        lock_match = lock_pattern.search(lock)
        if not manifest_match or not lock_match:
            raise RuntimeError("Could not find the crefy version in both Cargo files")
        if manifest_match.group(0) != lock_match.group(0):
            manifest_version = re.search(r'version\s*=\s*"([^"]+)"', manifest_match.group(0)).group(1)
            lock_version = re.search(r'version\s*=\s*"([^"]+)"', lock_match.group(0)).group(1)
            if manifest_version != lock_version:
                raise RuntimeError(f"Cargo.toml version {manifest_version} differs from Cargo.lock version {lock_version}")
        print("Cargo.toml and Cargo.lock versions match.")
        return 0

    if not VERSION_PATTERN.fullmatch(args.version):
        parser.error("version must be a semantic version such as 0.2.0")
    manifest = update(manifest_pattern, manifest, args.version, "Cargo.toml")
    lock = update(lock_pattern, lock, args.version, "Cargo.lock")
    manifest_path.write_text(manifest, encoding="utf-8")
    lock_path.write_text(lock, encoding="utf-8")
    print(f"Updated Cargo.toml and Cargo.lock to {args.version}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
