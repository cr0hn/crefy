# Project guidance

## Communication and language

- Communicate with the project owner in Spanish.
- Write all project artifacts in English: source code, comments, CLI messages, documentation, tests, and examples.
- The project is named `crefy`. It is a new project; do not search the web for an existing product with this name.
- Do not create GitHub Actions workflows unless the owner explicitly requests them.
- Public-facing introductory copy should explain the visitor problem and benefit; keep implementation detail in the relevant documentation.
- Keep private site files, reports, paths, and credentials out of the public repository.

## Purpose

Crefy is a fast, portable Rust CLI that analyzes the navigation graph of a generated static website. It should identify broken internal page links, cycles, and flows that cannot reach configured sinks; support extensible queries using a standard language; and provide detailed machine-readable output by default, with a human-readable mode. It is intended for local use and CI.

## Current implementation

- `src/main.rs` contains CLI parsing, HTML ingestion, graph construction, built-in checks, YAML configuration, Cypher queries, and reporting; `src/reachability.rs` contains the shared reverse-traversal core and bounded verification.
- `tests/cli.rs` contains end-to-end CLI tests.
- `README.md` documents behavior, configuration, commands, and known limitations; `llms.txt` is the assistant-facing reference.
- `docs/PROJECT_STATUS.md` records initial decisions, evidence, and outstanding work; revisit it when behavior or verification changes.
- The current design uses petgraph for graph algorithms and Grafeo 0.6.3 as an in-memory database for Cypher queries. The query model is `(:Page {url, exists})-[:LINKS_TO]->(:Page)`; missing targets have `exists = false`. Rust 1.100 or newer is required.
- This is an early implementation, not a finished release. Do not claim query compatibility, performance, portability across platforms, or successful tests without evidence for the current implementation.

## Development

- Prefer small, clear Rust modules and established libraries. Preserve deterministic, structured output and documented exit codes.
- Work on the generated HTML, not generator-specific source templates, unless requirements change.
- Keep README examples and limitations aligned with actual behavior. Do not overstate cycle detection or sink reachability: reaching a sink on at least one path does not mean every path terminates there.
- Run `cargo fmt --check`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` when the required Rust components and dependencies are available. Add focused tests for meaningful behavior and regressions.
- Kani is an additional bounded model checker: install with `cargo install --locked kani-verifier` and `cargo kani setup`, then run `cargo kani`. Describe any verification only within the harness assumptions and bounds; it does not replace ordinary tests. Do not claim a proof passed without a successful run.
- Respect existing work and avoid unrelated changes. Do not create CI configuration without explicit authorization.
