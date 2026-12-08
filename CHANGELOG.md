# Changelog

All notable changes to crefy are recorded here. This project follows semantic versioning while it remains before `1.0.0`.

## [0.2.1] - 2026-12-08

### Changed

- Summarize the 0.2.0 changes and the flow-pattern upgrade note in the README and changelog.

## [0.2.0] - 2026-12-08

### Changed

- `/x/*` now matches pages below `/x/` but no longer matches `/x/` itself. Review existing flow patterns when upgrading.
- Group `flow_cycle` findings by distinct elementary cycle, listing the affected sources.
- Report duplicate routes as warnings and analyze the file with the lexicographically first URL-encoded path.

### Added

- Resolve supported root `_redirects` rules before checking internal links. Optional `redirected_link` findings are off by default.
- Exclude links inside elements matching `ignore_links_in` CSS selectors from cycle and flow checks while retaining broken-link checks.
- Accept known findings with `--baseline`, report stale entries, and replace the baseline with `--update-baseline`.
- Support external HTTP(S) URLs and prefixes as terminal flow sinks.
- Override the configured site origin and path prefix with `--base-url`.
- Write a `config_error` issue when configuration fails and `--output` is supplied.

## [0.1.1] - 2026-12-03

### Fixed

- Resolve same-origin links correctly when a site is deployed under a URL path prefix.
- Ignore same-page fragment-only links as navigation self-loops.
- Preserve graph reachability while allowing navigation-cycle findings to be configured as errors, warnings, or off.

### Added

- Add representative generated-site fixtures and URL, subpath, flow, and CI exit-code regression coverage.
- Share the reverse-reachability core with bounded Kani verification and exhaustive small-graph tests.
- Publish prebuilt binaries for macOS ARM64 and x86-64, Linux ARM64 and x86-64, and Windows x86-64.
- Add a Homebrew tap and a Makefile for development checks, benchmark runs, packaging, releases, and tap updates.
- Add reproducible benchmark tooling and a capability comparison to the README.
