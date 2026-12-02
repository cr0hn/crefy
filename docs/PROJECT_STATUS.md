# Project status and decisions

This document records the decisions and evidence from initial development as observed on 2026-12-02. It is a point-in-time account, not a guarantee about later changes. For current user instructions and examples, see the [README](../README.md); for agent instructions, see [AGENTS.md](../AGENTS.md).

## Product intent

Crefy helps owners of growing static sites find broken or incomplete visitor journeys before publishing. The motivating case is an academy with many interlinked courses and recommendations: each link may work independently while a sequence loops, ends early, or misses a desired destination. A broken-link check alone does not establish whether complete journeys meet that goal.

The intended interface is a fast, portable Rust CLI that can run locally or in a CI pipeline. Machine-readable output is the default, with a human-readable option. Future checks should be expressible as Cypher queries over an in-memory graph. The project is early-stage; neither speed claims nor cross-platform portability have been established by a benchmark or release matrix.

## Decisions and constraints

- Input is a local directory of **generated HTML**, such as `public/` or `dist/`; it is not a crawl of a live site and it does not inspect generator source templates. The owner confirmed this distinction explicitly.
- Analysis must not make network requests. Absolute links to the same origin can only be recognized when `base_url` is configured; without it those links may be treated as external.
- Grafeo is the requested embedded, in-memory graph database and Cypher the requested query language. The current build uses Grafeo 0.6.3 with its Cypher feature and uses petgraph for built-in algorithms. Rust 1.100 or newer is required by the current dependency set.
- A `base_url` with a deployment subdirectory is not currently modeled correctly: page URLs are derived from the build directory root, so a site deployed under a URL prefix can report existing pages as missing. This was reproduced during the status review.
- A configured sink is absorbing for flow analysis: paths stop at the first matching sink. At least one successful route is not sufficient to prove every route reaches a sink. Built-in checks can flag unreachable sinks, reachable non-sink dead ends, and cycles before a sink. Only existing internal page links are traversed; broken links are separate issues and external links are excluded.
- An absolute same-page URL with a fragment can be treated as a self-link, even though a fragment-only link is ignored. This was reproduced during the status review and can cause a spurious cycle.
- Built-in checks are implemented in Rust using petgraph; Cypher applies to configured custom queries.
- A cycle need not trap visitors: it may have an exit. Flow-cycle reports and navigation-cycle reports should not claim otherwise.
- Custom queries execute in a read-only Grafeo session with external access disabled. Missing targets are represented as `Page` nodes with `exists = false` and `LINKS_TO` relationships.
- Communicate with the owner in Spanish; project artifacts are in English. Product-facing introductory copy should emphasize the problem and benefit. Keep technical information in usage/reference sections and `llms.txt`.
- Keep the repository public and free of secrets. Never add private site content, reports, local filesystem paths, or credentials to public artifacts. No GitHub Actions workflows should be created without explicit owner instruction.
- The owner's requested copyright is recorded in [LICENSE](../LICENSE). The monochrome SVG logo, landing source, and social-card source and image are included in the repository.

## Evidence from initial development

The following observations were made during initial development and should be rechecked after relevant changes:

- The existing integration tests passed locally on macOS with Rust 1.100.1, including checks for broken links, cycles, flow counterexamples, Cypher traversal, and rejection of mutating queries and external CSV reads. `cargo fmt --check` and Clippy also passed. This is not a platform matrix.
- A local generated Astro site was analyzed without uploading its contents. With its origin configured via `base_url`, the run found 64 pages, 865 internal links and 222 broken-link issues across 17 distinct missing targets. The 17 distinct reported missing targets were absent from the supplied build. Server-side redirects or rewrites outside that build could change the result. Private site paths and identifying details are intentionally excluded here.
- Kani was added alongside ordinary tests. Its `flow_patterns_match_expected_paths` harness passed for its documented set of 12 exact and prefix matching cases. A graph-traversal proof was attempted but not completed due to solver cost; the graph algorithms are not formally verified.
- Gitleaks found no secrets in staged files before the initial public pushes. This is a point-in-time scan, not proof that future changes or all possible secrets are safe.
- The landing was reviewed at desktop and mobile sizes. Its three full-width band padding findings were marked as false positives because the centered content has horizontal insets; the page background was changed to a cooler neutral. The scoped detector exception is recorded in `.impeccable/config.json`.

## Publication state

The source repository was public at <https://github.com/cr0hn/crefy>; see its Releases page for current published versions and available binaries. The landing source is in `docs/index.html`; it has not been deployed to a public website. The social card is present as SVG and PNG, with Open Graph and Twitter metadata on the landing. The card for the GitHub repository itself is a separate setting and was not configured during initial development because GitHub sign-in was required in the available browser. Until the landing is hosted, its own social preview cannot be verified end to end.

## Work remaining

These are candidates for prioritization, not promises of planned releases:

1. **Correctness against real builds:** broaden fixtures for HTML and URL handling, deployment under a subpath, redirects and rewrites, fragments, asset/page distinctions, generated links and edge cases. Decide which behaviors belong in scope before implementing them.
2. **Flow behavior and diagnostics:** verify witness paths and cycles across larger and more varied graphs, including alternative routes, repeated links, and broken targets. Make reports actionable without treating every cycle as a trap.
3. **Performance and portability:** measure large sites, memory, startup time and binary size; test supported operating systems and architectures. Publish claims only with reproducible evidence.
4. **Query and configuration robustness:** test supported Cypher constructs and error reporting, determinism and JSON value representations; document the limits of Grafeo's Cypher implementation and read-only protections.
5. **Formal verification:** extend Kani only where meaningful properties can be checked within practical bounds; document assumptions and any incomplete runs.
6. **Release readiness:** decide on versioning, distribution, security reporting and contribution processes, and repeat secret scans for future changes. CI configuration remains subject to the owner's explicit instruction.
7. **Landing and social preview:** choose a hosting approach compatible with the no-workflows instruction, verify social metadata against its eventual public URL, and set the repository's social image through GitHub when account access is available.
