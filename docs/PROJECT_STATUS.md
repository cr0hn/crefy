# Project status and decisions

This document records the decisions and evidence from initial development as observed on 2026-12-02. It is a point-in-time account, not a guarantee about later changes. For current user instructions and examples, see the [README](../README.md); for agent instructions, see [AGENTS.md](../AGENTS.md).

## Product intent

Crefy helps owners of growing static sites find broken or incomplete visitor journeys before publishing. The motivating case is an academy with many interlinked courses and recommendations: each link may work independently while a sequence loops, ends early, or misses a desired destination. A broken-link check alone does not establish whether complete journeys meet that goal.

The intended interface is a fast, portable Rust CLI that can run locally or in a CI pipeline. Machine-readable output is the default, with a human-readable option. Future checks should be expressible as Cypher queries over an in-memory graph. The project is early-stage; [benchmarks and platform checks](BENCHMARKS.md) record limited observations, not broad guarantees.

## Decisions and constraints

- Input is a local directory of **generated HTML**, such as `public/` or `dist/`; it is not a crawl of a live site and it does not inspect generator source templates. The owner confirmed this distinction explicitly.
- Analysis must not make network requests. Absolute links to the same origin can only be recognized when `base_url` is configured; without it those links may be treated as external.
- Grafeo is the requested embedded, in-memory graph database and Cypher the requested query language. The current build uses Grafeo 0.6.3 with its Cypher feature and uses petgraph for built-in algorithms. Rust 1.100 or newer is required by the current dependency set.
- A `base_url` can specify a deployment prefix, such as `https://example.com/docs/`; normalized page URLs and flow patterns include that prefix, and same-origin links outside the prefix are excluded. Regression tests cover the previously reproduced missing-page error under a prefix.
- A configured sink is absorbing for flow analysis: paths stop at the first matching sink. At least one successful route is not sufficient to prove every route reaches a sink. Built-in checks can flag unreachable sinks, reachable non-sink dead ends, and cycles before a sink. Existing internal links and links to external sinks are traversed; broken links are separate issues and unrelated external links are excluded.
- Same-page links with a fragment do not create navigation self-loops, including absolute URLs; a link to a different page with a fragment still connects to that page. Regression tests cover the previous false positive and `<base>` behavior.
- Built-in checks are implemented in Rust using petgraph; Cypher applies to configured custom queries.
- A cycle need not trap visitors: it may have an exit. Flow-cycle reports and navigation-cycle reports should not claim otherwise. Cycle checks default to `error`; YAML can set `checks.navigation_cycles` and `checks.flow_cycles` independently to `warning` or `off` without changing the graph. Reports include severity, and warning-only runs exit `0`.
- Custom queries execute in a read-only Grafeo session with external access disabled. Missing targets are represented as `Page` nodes with `exists = false` and `LINKS_TO` relationships.
- Communicate with the owner in Spanish; project artifacts are in English. Product-facing introductory copy should emphasize the problem and benefit. Keep technical information in usage/reference sections and `llms.txt`.
- Keep the repository public and free of secrets. Never add private site content, reports, local filesystem paths, or credentials to public artifacts. No GitHub Actions workflows should be created without explicit owner instruction.
- The owner's requested copyright is recorded in [LICENSE](../LICENSE). The monochrome SVG logo, landing source, and social-card source and image are included in the repository.

## Evidence from initial development

The following observations were made during initial development and should be rechecked after relevant changes:

- The existing integration tests passed locally on macOS with Rust 1.100.1, including checks for broken links, cycles, flow counterexamples, Cypher traversal, and rejection of mutating queries and external CSV reads. `cargo fmt --check` and Clippy also passed. This is not a platform matrix.
- A local generated Astro site was analyzed without uploading its contents. With its origin configured via `base_url`, the run found 64 pages, 865 internal links and 222 broken-link issues across 17 distinct missing targets. The 17 distinct reported missing targets were absent from the supplied build. Server-side redirects or rewrites outside that build could change the result. Private site paths and identifying details are intentionally excluded here.
- Kani verifies selected flow patterns and the shared reverse-reachability core for all directed two-node graphs and absorbing sets (610 checks). A separate conventional test compares it with transitive closure across 12,288 three-node configurations. A formal three-node proof was interrupted due to solver cost; this does not prove the full graph analysis or application.
- Gitleaks found no secrets in staged files before the initial public pushes. This is a point-in-time scan, not proof that future changes or all possible secrets are safe.
- The landing was reviewed at desktop and mobile sizes. Its three full-width band padding findings were marked as false positives because the centered content has horizontal insets; the page background was changed to a cooler neutral. The scoped detector exception is recorded in `.impeccable/config.json`.

## Publication state

The source repository is public at <https://github.com/cr0hn/crefy>. Release `v0.1.1` provides archives for macOS ARM64 and x86-64, Linux ARM64 and x86-64 (glibc 2.17), and Windows x86-64 MSVC. The `cr0hn/homebrew-tap` repository distributes architecture-specific macOS archives. The Makefile and release scripts build, package, verify checksums, publish releases and update the tap without GitHub Actions workflows. The Windows executable was cross-compiled but not run on Windows. The landing source is in `docs/index.html`; it has not been deployed to a public website. The social card is present as SVG and PNG, with Open Graph and Twitter metadata on the landing. The card for the GitHub repository itself is a separate setting and remains unconfigured. Until the landing is hosted, its own social preview cannot be verified end to end.

## Work remaining

These are candidates for prioritization, not promises of planned releases:

1. **Correctness against real builds:** continue broadening fixtures for redirects and rewrites, fragment targets, asset/page distinctions, generated links and edge cases. Root `_redirects` supports first-match 3xx redirects, one splat and chains up to 100 steps; other server rewrites remain outside the current model.
2. **Flow behavior and diagnostics:** verify witness paths and cycles across larger and more varied graphs, including alternative routes, repeated links, and broken targets. Make reports actionable without treating every cycle as a trap.
3. **Performance and portability:** broaden the recorded benchmarks to configured flows, cycles, broken links, Cypher and repeated/cold-cache runs; validate the Windows executable on a Windows host and assess additional architectures.
4. **Query and configuration robustness:** test supported Cypher constructs and error reporting, determinism and JSON value representations; document the limits of Grafeo's Cypher implementation and read-only protections.
5. **Formal verification:** extend Kani only where meaningful properties can be checked within practical bounds; document assumptions and any incomplete runs.
6. **Release maintenance:** keep platform builds, Homebrew formula checksums, checksums and release notes in sync; repeat secret scans for future changes. CI configuration remains subject to the owner's explicit instruction.
7. **Landing and social preview:** choose a hosting approach compatible with the no-workflows instruction, verify social metadata against its eventual public URL, and set the repository's social image through GitHub when account access is available.

## Redirect support

Root `_redirects` rules are applied before checking page existence. `redirected_link` is off by default and can be set to warning or error; redirect loops and unsupported statuses fail analysis. Tests cover a splat, rule ordering, a chain, a missing final target, the default level and unsupported status.

## Shared navigation and cycle grouping

`ignore_links_in` excludes links inside selected elements from the analysis graph while preserving broken-link checks and Cypher relationships. Flow-cycle findings enumerate elementary directed cycles and list all sources reaching each cycle before a sink. Dense graphs can contain exponentially many cycles. CLI fixtures cover ignored navigation, retained broken links, grouping, and multiple cycles in one strongly connected component.

## Duplicate routes

Duplicate normalized routes emit a warning and use the lexicographically first URL-encoded file path. A CLI fixture checks the selected file is analyzed and other findings remain visible.

## Baseline

`--baseline` compares stable issue keys and fails on new errors or stale entries; accepted findings remain in the report. `--update-baseline` explicitly replaces the selected baseline with current keys. Custom-query keys include their name and entire row; flow cycle keys include the flow name and canonical cycle. CLI tests cover updates, stale and new issues, and distinct query rows.

## External flow sinks

HTTP(S) URLs and prefixes can be terminal sinks. A configured external sink is valid even with no matching link, yielding unreachable sources. Matching is local and no availability check is performed. CLI fixtures cover exact, prefix and unlinked sinks.

## Base URL override

`--base-url` overrides the YAML origin and deployment prefix. A CLI fixture checks staging links and the resulting normalized paths.

## Configuration error reports

Configuration errors produce a `config_error` issue at `--output` and exit 2, with zero counts indicating incomplete analysis. CLI tests cover missing source and sink matches and invalid patterns.

## Pattern semantics

`/x/*` matches descendants below `/x/`, not `/x/` itself. This changes the earlier prefix behavior. CLI and unit tests cover the distinction; the Kani harness expectation was updated but has not been rerun as part of this change.
