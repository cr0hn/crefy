<div align="center">
  <img src="assets/crefy-logo.svg" width="120" height="120" alt="crefy logo">

# crefy

**Make sure every journey through your site has somewhere to go.**

[![GitHub repository](https://img.shields.io/badge/GitHub-cr0hn%2Fcrefy-24292f?logo=github&logoColor=white)](https://github.com/cr0hn/crefy)
[![License: MIT](https://img.shields.io/badge/License-MIT-7c3aed.svg)](LICENSE)
[![Rust 1.100+](https://img.shields.io/badge/Rust-1.100%2B-de5e3a?logo=rust&logoColor=white)](https://www.rust-lang.org/)

[Get started](#install) · [How crefy compares](#how-crefy-compares) · [Configure flows](#configure-your-site) · [Write a check](#write-your-own-checks) · [Landing page source](docs/index.html)

**For AI assistants: [read the llms.txt reference](llms.txt)**
</div>

---

A course recommendation leads back to itself. A link points to a page that no longer exists. A reader follows an interesting path and never reaches the page you hoped they would find.

As a site grows, those journeys become harder to check by hand. **crefy helps you find the gaps before your readers do.** Give it your built site and the destinations that matter; it will reveal broken links, cycles, and paths that can miss their destination. You can add your own checks as your site grows.

> **Early project:** interfaces may evolve. Initial performance measurements and platform checks are available in [benchmarks and platform checks](docs/BENCHMARKS.md); they are limited observations, not guarantees.

## Contents

- [Why crefy?](#why-crefy)
- [What's new in 0.2.0](#whats-new-in-020)
- [How crefy compares](#how-crefy-compares)
- [Install](#install)
- [Changelog](CHANGELOG.md)
- [Your first check](#your-first-check)
- [Configure your site](#configure-your-site)
- [Use in CI/CD](#use-in-cicd)
- [What crefy detects](#what-crefy-detects)
- [Write your own checks](#write-your-own-checks)
- [How it works and what it can see](#how-it-works-and-what-it-can-see)
- [Development and contributions](#development-and-contributions)
- [License](#license)

## Why crefy?

A large academy might connect each course to related lessons, recommendations, and a purchase page. Each link can work on its own while the journey still falls short: recommendations can loop, a path can end early, or a reader may never reach the intended destination.

A broken-link checker can tell you whether a destination exists, but that alone does not establish whether a visitor can reach the right destination or become caught in a loop.

crefy helps you look at those journeys as a whole. It shows where paths can go wrong, gives you an example route to investigate, and lets you check the destinations that matter to your site before you publish.

## What's new in 0.2.0

- **Fewer false alarms:** supported `_redirects` rules are resolved before links are checked, and duplicate routes produce a warning instead of stopping the analysis. See [redirects](#redirects) and [duplicate routes](#duplicate-routes).
- **Quieter flow reports:** exclude shared headers, footers, and other navigation with CSS selectors, and see one finding per distinct cycle with its affected sources. See [shared navigation and flow cycles](#shared-navigation-and-flow-cycles).
- **Accepted findings:** use a [baseline](#baseline) to record known issues and detect entries that have gone stale.
- **External destinations:** configure an external checkout or another HTTP(S) URL as a [flow sink](#external-flow-sinks), without a network availability check.
- **Easier CI configuration:** `--base-url` overrides the configured site URL, and configuration errors can be written to the report with `--output`.

**Upgrade note:** `/x/*` now matches pages below `/x/` but no longer matches `/x/` itself. Review existing flow patterns when upgrading. See the [changelog](CHANGELOG.md) for the full list of changes.

## How crefy compares

Several established tools do an excellent job checking whether links and resources resolve. Crefy focuses on a different question: **does a visitor's journey through internal pages reach the destination your site intends?** Use a link checker alongside Crefy when you also need external URL, asset, or fragment validation.

| Capability | crefy | [lychee](https://github.com/lycheeverse/lychee) | [htmltest](https://github.com/wjdp/htmltest) | [Linkinator](https://github.com/JustinBeckwith/linkinator) |
| --- | --- | --- | --- | --- |
| Checks generated local HTML | Yes | Yes | Yes | Yes |
| Checks broken internal page links | Yes | Yes | Yes | Yes |
| Checks external URLs | No | Yes | Yes | Yes |
| Validates fragment targets | No | Optional | Yes | Optional |
| Finds navigation cycles and dead-end routes | Yes | Not documented | Not documented | Not documented |
| Checks configured source-to-destination flows | Yes | Not documented | Not documented | Not documented |
| Custom graph checks with Cypher | Yes | Not documented | Not documented | Not documented |

“Not documented” means the project's published documentation does not describe that capability; it is not a claim about every possible extension. Feature descriptions are based on the projects' [lychee documentation](https://github.com/lycheeverse/lychee#features), [htmltest documentation](https://github.com/wjdp/htmltest#whats-tested), and [Linkinator documentation](https://github.com/JustinBeckwith/linkinator#features). See the [benchmark notes](docs/BENCHMARKS.md) for a measured run on a shared synthetic site and why its timings are not a performance ranking.

## Install

Prebuilt archives for macOS (Apple Silicon and Intel), Linux (x86-64 and ARM64), and Windows (x86-64) are published on [GitHub Releases](https://github.com/cr0hn/crefy/releases). Linux archives target glibc. The Windows archive targets 64-bit Windows with the MSVC runtime.

| Operating system | Architectures | Archive |
| --- | --- | --- |
| macOS | Apple Silicon (`aarch64`), Intel (`x86_64`) | `.tar.gz` |
| Linux | ARM64 (`aarch64`), x86-64 (`x86_64`), glibc 2.17 or newer | `.tar.gz` |
| Windows | x86-64 (`x86_64`), MSVC | `.zip` |

On macOS, install the prebuilt binary with Homebrew:

```sh
brew tap cr0hn/tap
brew trust --formula cr0hn/tap/crefy
brew install cr0hn/tap/crefy
```

Homebrew requires explicit trust for third-party taps in current releases. This grants trust only to the `crefy` formula. It downloads the architecture-matched macOS archive and verifies its SHA-256 checksum.

The macOS binaries are not code-signed or notarized. A manual download may trigger a Gatekeeper warning; Homebrew validates the archive against the formula's SHA-256 before installation.

To build from source instead, install [Rust](https://www.rust-lang.org/tools/install) 1.100 or newer, including Cargo. Then install crefy from GitHub:

```sh
cargo install --git https://github.com/cr0hn/crefy --locked
crefy --version
```

To build from a local checkout instead, run `cargo install --path . --locked` in the project directory. Cargo installs the binary into its binary directory; ensure that directory is on your `PATH`. You can also run `cargo run -- <arguments>` from the checkout.

## Your first check

Build your site first, then point Crefy at the directory containing the generated HTML. For example:

```sh
# Hugo, Astro, and other generators may use different output directories.
crefy public
crefy dist --human
```

A successful analysis prints a JSON report to stdout by default. For example, a site with one page and no links produces:

```json
{
  "schema_version": 1,
  "pages": 1,
  "links": 0,
  "issues": []
}
```

Save a report to a file or display it in a human-readable format:

```sh
crefy dist --config crefy.yaml --output report.json
crefy dist --config crefy.yaml --human
crefy --help
```

The report has a schema version, page and distinct internal-link counts, and a list of issues. Each issue includes a `code`, `severity` (`error` or `warning`), a `message`, relevant `pages`, and structured `details`. Its possible codes are `broken_link`, `navigation_cycle`, `unreachable_sink`, `flow_dead_end`, `flow_cycle`, `custom_query`, `redirected_link`, `duplicate_route`, `stale_baseline_entry`, and `config_error`. The format selected by `--human` applies to file output as well.

| Exit code | Meaning |
| --- | --- |
| `0` | Analysis completed without errors; warnings may still be present. |
| `1` | Analysis completed and found at least one error. |
| `2` | Input, configuration, command-line, or execution error. |

Errors are written to stderr. Build the site before running crefy.

## Use in CI/CD

Run crefy after building your site and retain `report.json` as a pipeline artifact, even if the check reports issues. Use your CI system's equivalent of an always-run artifact step; no vendor-specific workflow is required. The report is written for exit codes `0` and `1`. Configuration errors produce a `config_error` issue with exit code `2` when `--output` is supplied; its page and link counts are zero because analysis is incomplete. Other execution errors may not produce a report. Use a clean output path so a previous run cannot be mistaken for the current one.

For example, this POSIX shell snippet distinguishes a result without errors, error findings and execution errors while preserving the original exit code:

```sh
if crefy dist --config crefy.yaml --output report.json; then
  echo "No errors found; inspect report.json for warnings."
else
  status=$?
  case "$status" in
    1) echo "Navigation issues found; inspect report.json." >&2 ;;
    2) echo "Crefy could not complete the analysis; inspect stderr." >&2 ;;
    *) echo "Crefy exited unexpectedly with status $status." >&2 ;;
  esac
  exit "$status"
fi
```

Configure the artifact upload separately so it still runs after a nonzero exit; failing immediately without an always-run upload can prevent the report from being retained.

## Configure your site

Pass a YAML file with `--config` (or `-c`). Configuration is optional; without it Crefy checks broken links and cycles.

```yaml
# Optional; enables recognition of same-origin absolute links.
base_url: https://example.com/

flows:
  - name: course-to-sale
    sources:
      - /courses/*
    sinks:
      - /purchase/

queries:
  - name: missing-pages
    message: A referenced page is missing.
    cypher: |
      MATCH (p:Page)
      WHERE p.exists = false
      RETURN p.url AS url
```

`base_url` must be an HTTP(S) URL. Use your site's public URL when its HTML contains absolute links to the same site. For a site deployed below a URL prefix, include that prefix, for example `https://example.com/docs/`: page URLs, source and sink patterns, and query results then include `/docs/`. Same-origin links outside that prefix are outside the analyzed site. The placeholder origin used when this option is omitted cannot identify absolute links to your site as internal.

Flow patterns match normalized page paths exactly, or by prefix if they end in `*`. For example, `/courses/*` matches `/courses/rust/` but not `/courses/`, while `/purchase/` matches that path exactly. This changes previous behavior, where `/courses/*` also matched `/courses/`. A flow needs at least one source pattern and one sink pattern, sources must match an existing page, and sinks must either match an existing page or include a valid external URL pattern; otherwise analysis fails with an error. A page may be both a source and a sink.

### Reduce cycle noise in CI

Navigation cycles can be intentional, for example when a shared menu links pages to one another. The default treats both navigation cycles and cycles in configured flows as errors. To keep them visible without failing the pipeline, set them to warnings:

```yaml
checks:
  navigation_cycles: warning
  flow_cycles: warning
```

Each setting accepts `error` (the default), `warning` or `off`. Warnings remain in both JSON and human reports but do not cause exit code `1`; `off` suppresses that category of issue. These controls affect reporting only: they do not remove graph links or change reachability and Cypher queries. Broken links, unreachable sinks, dead ends, and custom-query results remain errors. A warning-only report exits `0`; inspect its `issues` array if warnings matter to your pipeline.

Flow checks treat matching sinks as absorbing destinations: a path is considered complete when it first reaches a sink. For each source, Crefy reports a `flow_dead_end` when an internal path reaches a non-sink page with no internal outgoing links, and a `flow_cycle` when a cycle can be reached before a sink. These issues include an example path; cycle details also include a closed cycle. Such issues can occur even when an alternative path reaches a sink. An `unreachable_sink` issue additionally identifies a source with no path to any matching sink. Existing internal links and links to matching external sinks are included in these checks; other external links and broken links are excluded, with broken links reported separately.

## What crefy detects

- **Broken links:** an internal page link points to a normalized path with no corresponding generated HTML page. The issue includes the source and missing target. Repeated links between the same source and target are deduplicated.
- **Navigation cycles:** a group of mutually reachable pages, or a page linking to itself. An issue describes the group, not every possible cycle within it. A cycle can have exits and does not by itself mean that visitors are trapped.
- **Flow problems:** a configured source cannot reach a sink (`unreachable_sink`), or it can follow an internal path to a non-sink dead end (`flow_dead_end`) or a cycle before reaching a sink (`flow_cycle`). Flow issues include the flow name and, for dead ends and cycles, a witness path. Flow cycles also list all affected sources.

## Shared navigation and flow cycles

Use `ignore_links_in: [header, footer, nav, "[data-crefy-ignore]"]` to exclude links inside elements matching these CSS selectors from navigation-cycle and flow analysis. Broken links are still checked, and custom Cypher queries still see the links. Invalid selectors are configuration errors. If the same source and destination also occur outside ignored elements, that edge remains in the analysis graph.

Each `flow_cycle` describes one distinct elementary directed cycle and includes `details.sources`, the sorted source pages that can reach it before a sink. `details.path` is a witness for the first source; `details.cycle` is the cycle. A source may appear in several cycle issues. The number of elementary cycles can grow exponentially in dense graphs, so cycle analysis can be expensive; use selectors or disable `checks.flow_cycles` when appropriate.

`--base-url https://staging.example/` overrides `base_url` in the YAML configuration, including its deployment path prefix.

## External flow sinks

Flow sinks can be absolute HTTP(S) URLs or prefixes ending in `*`, such as `https://app.example.com/buy/*`. Matching outbound links lead to terminal nodes for that flow; no network request checks them. An external sink is valid even when no link matches it, in which case affected sources cannot reach it. Other external links remain excluded from that flow. External terminal nodes are not included in the page/link counts or the Cypher graph. Fragments are ignored; query strings participate in matching.

## Baseline

Use `--baseline accepted.json` to accept recorded issue keys while keeping all findings in the report. Accepted errors do not cause exit 1; new errors do. A recorded key that no longer occurs produces an error `stale_baseline_entry`. Create or replace the file with `--baseline accepted.json --update-baseline`; this explicitly accepts the current findings and removes stale entries. Review baseline changes before committing them. Updating requires a successful analysis.

The JSON baseline stores versioned, sorted keys. Keys use issue code and relevant URLs; flow keys also include the flow name, and flow cycles use their canonical cycle rather than the witness path or affected sources. Custom query keys include the query name and complete result row, so a changed row is a new issue and makes its old key stale. Identical keys are accepted together. Warnings can be recorded but do not cause exit 1 on their own.

## Duplicate routes

When several HTML files normalize to the same route, Crefy emits one `duplicate_route` warning and analyzes the file whose URL-encoded file path sorts first lexicographically. The issue lists all candidate file paths and the selected one. Other candidates are not analyzed.

## Redirects

Crefy reads the root `_redirects` file before checking internal page targets. Rules use `from to [status]`, with an optional single `*` captured as `:splat`; the first matching rule wins and redirect chains are followed. Omitted status and 3xx statuses are supported. Other statuses, including 200 rewrites, are rejected. Cyclic chains and chains longer than 100 steps are errors. Rules match URL paths exactly; host-specific rules, named placeholders, conditions and forced redirect syntax are not supported. External redirect destinations are not checked over the network.

A missing original route that redirects to an existing page is not broken. Set `checks.redirected_links: warning` to report `redirected_link` issues; the default is `off`, and `error` is also available. A redirect to a missing internal page is a `broken_link` to the final target.

## Write your own checks

Crefy uses Grafeo 0.6.3, an embedded in-memory graph database, to execute custom Cypher queries. Custom queries must be read-only; Crefy rejects statements Grafeo identifies as modifying the graph. Each returned row produces a `custom_query` issue containing the configured query name and message, together with the returned column values. A query returning no rows produces no issues. Write checks that return only the cases you want to flag.

The query graph contains nodes labeled `Page` with these properties:

| Property | Meaning |
| --- | --- |
| `url` | Normalized URL path. |
| `exists` | `true` for a generated page; `false` for a referenced page that does not exist in the build. |

A directed `LINKS_TO` relationship connects each source page to its target. A target may represent a missing page. For example, the following query returns missing pages, one issue per returned row:

```yaml
queries:
  - name: missing-pages
    message: A referenced page is missing.
    cypher: |
      MATCH (p:Page)
      WHERE p.exists = false
      RETURN p.url AS url
```

This duplicates the built-in broken-link check and is intended as a minimal query example. Built-in flow and cycle checks are implemented in Rust using petgraph; configured custom checks are expressed in Cypher. Grafeo supports Cypher through its own implementation; compatibility with every Cypher dialect and portability across all platforms have not been verified. See the [Grafeo Cypher documentation](https://docs.grafeo.dev/model-and-query/cypher/) for its supported syntax and limitations.

## How it works and what it can see

Crefy is a Rust CLI that builds an in-memory navigation graph from generated HTML. It runs locally without crawling or network requests during analysis, and it needs no database server.

Crefy reads generated HTML, not generator templates or JavaScript execution. It follows `a` and `area` links, honors the first HTML `base` element, resolves relative URLs, and ignores external origins except configured external flow sinks, fragments, and links to non-HTML assets. It assumes UTF-8 input and normalizes `index.html` and `.html` pages to trailing-slash routes. Except for supported `_redirects` rules, it does not model server rewrites, query-string-dependent content, HTTP status, JavaScript-generated links, or fragment targets. Same-page links with fragments are ignored; links with fragments to another page still connect to that page. Sites with custom URL mappings may need additional support.

## Development and contributions

See [project status and design decisions](docs/PROJECT_STATUS.md) for known limitations, validation, and priorities, and [benchmarks and platform checks](docs/BENCHMARKS.md) for reproducible measurements.

The Makefile provides local development and release commands. Run `make help` to see the full list. Common checks are:

```sh
make check
make kani
make benchmark BENCH_ARGS="--pages 10000 --links-per-page 4"
```

Release builds use macOS target support from the Rust toolchain, [`cargo-zigbuild`](https://github.com/rust-cross/cargo-zigbuild) and Zig for Linux targets, and [`cargo-xwin`](https://github.com/rust-cross/cargo-xwin) for Windows MSVC. Install the Rust helpers with `make release-tooling`; install Zig separately (for example, `brew install zig` on macOS). To prepare the next release, run `make version-bump VERSION=0.1.2`, update [CHANGELOG.md](CHANGELOG.md), and add notes under `docs/releases/`. Then run `make release`, review and commit the generated Homebrew formula, and run `make publish-release` followed by `make publish-tap`. The release commands publish tags, binaries and formulae; they do not create GitHub Actions workflows.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
```

For bounded model checking, install [Kani](https://model-checking.github.io/kani/install-guide.html) on a supported platform and run its proof harness:

```sh
cargo install --locked kani-verifier
cargo kani setup
cargo kani
```

Kani verifies the pattern-matching helper and the shared reverse-reachability core for all directed graphs of two nodes and their absorbing sets. A separate conventional test compares that core against transitive closure over 12,288 three-node configurations. These bounded checks do not prove the full graph analysis or application correct and do not replace the ordinary tests.

Contributions and issue reports are welcome. When reporting a problem, include a small generated-site fixture, the command and configuration used, and the expected and actual behavior. Keep examples and documentation in English.

## License

MIT. See [LICENSE](LICENSE).

Flow patterns must be absolute paths or `*`; sink patterns may also be absolute HTTP(S) URLs. Only a final `*` is supported. Invalid patterns, selectors, configuration and queries produce `config_error` reports when `--output` is supplied.
