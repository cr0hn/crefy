# crefy

[Project overview](docs/index.html) · [LLM reference](llms.txt) · [Quick start](#quick-start) · [Configuration](#configure-flows-and-custom-checks)

<img src="assets/crefy-logo.svg" width="96" height="96" alt="crefy logo">

Crefy analyzes the navigation graph of a **built static website**. Use it to find links to missing pages, identify groups of pages that form navigation cycles, and check whether navigation paths from selected pages lead to a desired destination. Add project-specific checks as Cypher queries over the graph.

Crefy is a Rust command-line application. It reads a local build directory such as `public/` or `dist/`; it does not crawl a live website or send network requests during analysis. Its graph and query database live in memory; no database server is required. JSON output and meaningful exit codes make it suitable for automated checks and LLM-assisted review.

> Crefy is an early implementation. The existing integration tests pass locally, but performance and portability across platforms have not yet been verified.

## Install

Install [Rust](https://www.rust-lang.org/tools/install) 1.100 or newer, including Cargo, and then run from the project directory:

```sh
cargo install --path . --locked
crefy --version
```

This builds and installs the binary into Cargo's binary directory. Ensure that directory is on your `PATH`. Alternatively, use `cargo run -- <arguments>` from the repository.

## Quick start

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

Errors are written to stderr. In CI, a command such as `crefy dist --config crefy.yaml --output report.json` fails the step when it finds issues; retain `report.json` if your CI system needs it as an artifact. Build the site before running Crefy.

## Configure flows and custom checks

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

## Understand the built-in checks

- **Broken links:** an internal page link points to a normalized path with no corresponding generated HTML page. The issue includes the source and missing target. Repeated links between the same source and target are deduplicated.
- **Navigation cycles:** a group of mutually reachable pages, or a page linking to itself. An issue describes the group, not every possible cycle within it. A cycle can have exits and does not by itself mean that visitors are trapped.
- **Flow problems:** a configured source cannot reach a sink (`unreachable_sink`), or it can follow an internal path to a non-sink dead end (`flow_dead_end`) or a cycle before reaching a sink (`flow_cycle`). Flow issues include the flow name and, for dead ends and cycles, a witness path.

## Write Cypher checks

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

This duplicates the built-in broken-link check and is intended as a minimal query example. Built-in flow and cycle analysis also uses petgraph. Grafeo supports Cypher through its own implementation; compatibility with every Cypher dialect and portability across all platforms have not been verified. See the [Grafeo Cypher documentation](https://docs.grafeo.dev/model-and-query/cypher/) for its supported syntax and limitations.

## Scope and limitations

Crefy reads generated HTML, not generator templates or JavaScript execution. It follows `a` and `area` links, honors the first HTML `base` element, resolves relative URLs, and ignores external origins, fragments, and links to non-HTML assets. It assumes UTF-8 input and normalizes `index.html` and `.html` pages to trailing-slash routes. It does not model server rewrites, redirects, query-string-dependent content, HTTP status, JavaScript-generated links, or fragment targets. Deployments under a URL subpath and sites with custom URL mappings may need additional support.

## Development and contributions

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
