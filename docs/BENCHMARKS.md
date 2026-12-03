# Performance and platform checks

These are observations, not performance guarantees. Re-run them after code, dependency or environment changes.

## Reproducible synthetic benchmark

On 2026-12-03, a release build (`cargo build --release --locked`) was run on macOS 26.7.1, Apple M2 Max, Rust 1.100.1. `scripts/benchmark.py` generates a temporary site in which each page links to up to four subsequent pages; links are distinct, internal, valid, and acyclic. The timed interval includes the crefy process and report generation, but excludes creation and deletion of the fixture. The script checks reported page/link counts. Peak resident memory is reported by the operating system for the child process. Each figure below is one run with filesystem caches potentially warm; there were other processes on the machine.

| Pages | Links | Wall time | Peak resident memory |
| ---: | ---: | ---: | ---: |
| 10,000 | 39,990 | 0.872 s | 23.4 MiB |
| 100,000 | 399,990 | 8.141 s | 155.9 MiB |

## Shared-site comparison with lychee

A single additional run on the same host used the 10,000-page, 39,990-link fixture above. Both tools ran locally against that generated HTML, with fixture creation outside the timed interval. `crefy` used its release binary and wrote its JSON report to `/dev/null`. `lychee` 0.24.2 ran with `--offline --root-dir <site> --index-files index.html --quiet --output /dev/null <site>`. Both exited successfully.

| Tool and scope | Wall time | Peak resident memory |
| --- | ---: | ---: |
| crefy: graph construction, built-in analysis, JSON report | 0.589 s | 21.9 MiB |
| lychee: local link validation | 1.389 s | 26.5 MiB |

This is context, not a head-to-head speed claim: the tools perform different work. Crefy builds a navigation graph and reports routes and cycles; lychee validates local links. This was one run, not a repeated median, and filesystem caching and process scheduling may affect it. Do not infer that either tool is generally faster or uses less memory from these figures. Both tools are useful together because lychee checks links and resources beyond Crefy's navigation scope. Reproduce the run with `python3 scripts/compare-benchmark.py --pages 10000 --links-per-page 4` after building crefy in release mode and installing lychee. Record tool versions and environment when publishing new results.

Reproduce on macOS or Linux with Python 3 and a release build:

```sh
cargo build --release --locked
python3 scripts/benchmark.py --pages 10000 --links-per-page 4
python3 scripts/benchmark.py --pages 100000 --links-per-page 4
```

This sparse, acyclic workload uses no custom configuration, flows, broken links, cycles, or Cypher queries. It does not characterize those workloads, cold disks, concurrent execution, repeated runs, throughput, or worst cases. Fixture creation requires space and many filesystem entries. Python's `resource` module is not available on native Windows.

## Platform validation

On 2026-12-03, the test suite passed on macOS ARM64, macOS x86-64 under Rosetta, and Linux ARM64 in Rust 1.100 containers. It also passed in a Linux x86-64 Rust 1.100 container under emulation on an ARM64 host; this validates the x86-64 Linux userspace and binary behavior under emulation, not native x86-64 hardware. A `cargo check --locked --target x86_64-pc-windows-gnu` passed from macOS; this is a compile check only, not a Windows binary execution or runtime test. Windows runtime and other architectures remain unverified. See the release assets for the platforms actually distributed.
