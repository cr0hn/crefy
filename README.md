<div align="center">
  <img src="assets/crefy-logo.svg" width="120" height="120" alt="crefy logo">

# crefy

**Make sure every journey through your site has somewhere to go.**

[![GitHub repository](https://img.shields.io/badge/GitHub-cr0hn%2Fcrefy-24292f?logo=github&logoColor=white)](https://github.com/cr0hn/crefy)
[![License: MIT](https://img.shields.io/badge/License-MIT-7c3aed.svg)](LICENSE)
[![Rust 1.100+](https://img.shields.io/badge/Rust-1.100%2B-de5e3a?logo=rust&logoColor=white)](https://www.rust-lang.org/)

[Get started](#install) · [Configure flows](#configure-your-site) · [Write a check](#write-your-own-checks) · [Landing page source](docs/index.html)

**For AI assistants: [read the llms.txt reference](llms.txt)**
</div>

---

A course recommendation leads back to itself. A link points to a page that no longer exists. A reader follows an interesting path and never reaches the page you hoped they would find.

As a site grows, those journeys become harder to check by hand. **crefy helps you find the gaps before your readers do.** Give it your built site and the destinations that matter; it will reveal broken links, cycles, and paths that can miss their destination. You can add your own checks as your site grows.

> **Early project:** behavior and interfaces may evolve. Performance and cross-platform portability have not yet been verified.

## Contents

- [Why crefy?](#why-crefy)
- [Install](#install)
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

## Install

A prebuilt macOS Apple Silicon binary is available from [GitHub Releases](https://github.com/cr0hn/crefy/releases). Other platforms can build from source.

Install [Rust](https://www.rust-lang.org/tools/install) 1.100 or newer, including Cargo. Then install crefy from GitHub:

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

The report has a schema version, page and distinct internal-link counts, and a list of issues. Each issue includes a `code`, a `message`, relevant `pages`, and structured `details`. Its possible codes are `broken_link`, `navigation_cycle`, `unreachable_sink`, `flow_dead_end`, `flow_cycle`, and `custom_query`. The format selected by `--human` applies to file output as well.

| Exit code | Meaning |
| --- | --- |
| `0` | Analysis completed and found no issues. |
| `1` | Analysis completed and found at least one issue. |
| `2` | Input, configuration, command-line, or execution error. |

Errors are written to stderr. Build the site before running crefy.

## Use in CI/CD

Run crefy after building your site and retain `report.json` as a pipeline artifact, even if the check reports issues. Use your CI system's equivalent of an always-run artifact step; no vendor-specific workflow is required. The report is written for exit codes `0` and `1`; an execution error (`2`) may not produce a report. Use a clean output path so a previous run cannot be mistaken for the current one.

For example, this POSIX shell snippet distinguishes a clean result, findings and execution errors while preserving the original exit code:

```sh
if crefy dist --config crefy.yaml --output report.json; then
  echo "No navigation issues found."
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

`base_url` must be an HTTP(S) URL. Use your site's public origin when its HTML contains absolute links to the same site. The placeholder origin used when this option is omitted cannot identify absolute links to your site as internal.

Flow patterns match normalized page paths exactly, or by prefix if they end in `*`. For example, `/courses/*` matches `/courses/rust/`, while `/purchase/` matches that path exactly. A flow needs at least one source pattern and one sink pattern, and each set must match at least one existing page; otherwise analysis fails with an error. A page may be both a source and a sink.

Flow checks treat matching sinks as absorbing destinations: a path is considered complete when it first reaches a sink. For each source, Crefy reports a `flow_dead_end` when an internal path reaches a non-sink page with no internal outgoing links, and a `flow_cycle` when a cycle can be reached before a sink. These issues include an example path; cycle details also include a closed cycle. Such issues can occur even when an alternative path reaches a sink. An `unreachable_sink` issue additionally identifies a source with no path to any matching sink. Only existing internal page links are included in these checks; external links and broken links are excluded, with broken links reported separately.

## What crefy detects

- **Broken links:** an internal page link points to a normalized path with no corresponding generated HTML page. The issue includes the source and missing target. Repeated links between the same source and target are deduplicated.
- **Navigation cycles:** a group of mutually reachable pages, or a page linking to itself. An issue describes the group, not every possible cycle within it. A cycle can have exits and does not by itself mean that visitors are trapped.
- **Flow problems:** a configured source cannot reach a sink (`unreachable_sink`), or it can follow an internal path to a non-sink dead end (`flow_dead_end`) or a cycle before reaching a sink (`flow_cycle`). Flow issues include the flow name and, for dead ends and cycles, a witness path.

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

Crefy reads generated HTML, not generator templates or JavaScript execution. It follows `a` and `area` links, honors the first HTML `base` element, resolves relative URLs, and ignores external origins, fragments, and links to non-HTML assets. It assumes UTF-8 input and normalizes `index.html` and `.html` pages to trailing-slash routes. It does not model server rewrites, redirects, query-string-dependent content, HTTP status, JavaScript-generated links, or fragment targets. Deployments under a URL subpath and sites with custom URL mappings may need additional support.

## Development and contributions

See [project status and design decisions](docs/PROJECT_STATUS.md) for known limitations, validation, and priorities.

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

The `flow_patterns_match_expected_paths` harness checks 12 combinations of exact and prefix flow patterns using the actual matching helper. This harness has passed locally. Its assumptions and assertions define the scope of that result: it does not verify the graph algorithms or the application as a whole, and it does not replace the ordinary tests.

Contributions and issue reports are welcome. When reporting a problem, include a small generated-site fixture, the command and configuration used, and the expected and actual behavior. Keep examples and documentation in English.

## License

MIT. See [LICENSE](LICENSE).
