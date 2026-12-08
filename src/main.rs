mod cycles;
mod reachability;
mod redirects;

use anyhow::{bail, Context, Result};
use clap::Parser;
use grafeo::{GrafeoDB, Identity, Role, Value};
use petgraph::{
    algo::kosaraju_scc,
    graph::{DiGraph, NodeIndex},
    visit::EdgeRef,
    Direction,
};
use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    path::{Path, PathBuf},
};
use url::Url;
use walkdir::WalkDir;

#[derive(Parser)]
#[command(version, about = "Inspect the navigation graph of a built static site")]
struct Args {
    /// Directory containing the generated site
    site: PathBuf,
    /// Optional YAML configuration
    #[arg(short, long)]
    config: Option<PathBuf>,
    /// Override the configured public site URL
    #[arg(long)]
    base_url: Option<String>,
    /// Render a human-readable report instead of JSON
    #[arg(long)]
    human: bool,
    /// Write the report to this file instead of stdout
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Accept previously recorded issue keys
    #[arg(long)]
    baseline: Option<PathBuf>,
    /// Replace the baseline with the current issue keys
    #[arg(long, requires = "baseline")]
    update_baseline: bool,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    /// Public site origin, used to identify same-origin absolute links.
    base_url: Option<String>,
    ignore_links_in: Vec<String>,
    checks: Checks,
    flows: Vec<Flow>,
    queries: Vec<Query>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum CheckLevel {
    #[default]
    Error,
    Warning,
    Off,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Checks {
    navigation_cycles: CheckLevel,
    flow_cycles: CheckLevel,
    redirected_links: CheckLevel,
}
impl Default for Checks {
    fn default() -> Self {
        Self {
            navigation_cycles: CheckLevel::Error,
            flow_cycles: CheckLevel::Error,
            redirected_links: CheckLevel::Off,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Flow {
    name: String,
    sources: Vec<String>,
    sinks: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    name: String,
    cypher: String,
    message: String,
}
#[derive(Serialize)]
struct Issue {
    code: String,
    severity: CheckLevel,
    message: String,
    pages: Vec<String>,
    details: serde_json::Value,
}
#[derive(Serialize)]
struct Report {
    schema_version: u32,
    pages: usize,
    links: usize,
    issues: Vec<Issue>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineKey {
    code: String,
    urls: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scope: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Baseline {
    version: u32,
    entries: BTreeSet<BaselineKey>,
}

fn baseline_key(issue: &Issue) -> BaselineKey {
    let (urls, scope) = match issue.code.as_str() {
        "custom_query" => (
            vec![],
            Some(
                serde_json::json!({"query": issue.details["query"], "row": issue.details["row"]})
                    .to_string(),
            ),
        ),
        "flow_cycle" => (
            issue.details["cycle"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
            issue.details["flow"].as_str().map(str::to_owned),
        ),
        "flow_dead_end" | "unreachable_sink" => (
            issue.pages.iter().take(1).cloned().collect(),
            issue.details["flow"].as_str().map(str::to_owned),
        ),
        _ => (issue.pages.clone(), None),
    };
    BaselineKey {
        code: issue.code.clone(),
        urls,
        scope,
    }
}

fn apply_baseline(args: &Args, report: &mut Report) -> Result<BTreeSet<BaselineKey>> {
    let Some(path) = &args.baseline else {
        return Ok(BTreeSet::new());
    };
    let current: BTreeSet<_> = report.issues.iter().map(baseline_key).collect();
    if args.update_baseline {
        fs::write(
            path,
            format!(
                "{}\n",
                serde_json::to_string_pretty(&Baseline {
                    version: 1,
                    entries: current.clone()
                })?
            ),
        )
        .context("cannot write baseline")?;
        return Ok(current);
    }
    let baseline: Baseline =
        serde_json::from_str(&fs::read_to_string(path).context("cannot read baseline")?)
            .context("invalid baseline")?;
    if baseline.version != 1 {
        bail!("unsupported baseline version {}", baseline.version);
    }
    for key in baseline.entries.difference(&current) {
        report.issues.push(issue(
            "stale_baseline_entry",
            format!("Baseline entry no longer occurs: {}", key.code),
            key.urls.clone(),
            serde_json::json!({"key": key}),
        ));
    }
    report
        .issues
        .sort_by(|a, b| (&a.code, &a.pages, &a.message).cmp(&(&b.code, &b.pages, &b.message)));
    Ok(baseline.entries)
}

#[derive(Debug)]
struct ConfigError(String);
impl std::fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl std::error::Error for ConfigError {}
fn config_error(message: impl Into<String>) -> anyhow::Error {
    ConfigError(message.into()).into()
}

fn validate_pattern(pattern: &str, external_allowed: bool) -> Result<()> {
    if pattern == "*" {
        return Ok(());
    }
    let prefix = pattern.strip_suffix('*').unwrap_or(pattern);
    if prefix.contains('*') || prefix.is_empty() {
        return Err(config_error(format!("invalid flow pattern: {pattern}")));
    }
    if prefix.starts_with('/') && !prefix.starts_with("//") && !prefix.contains(['?', '#']) {
        return Ok(());
    }
    if external_allowed
        && Url::parse(prefix).is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some()
                && url.fragment().is_none()
        })
    {
        return Ok(());
    }
    Err(config_error(format!("invalid flow pattern: {pattern}")))
}

fn page_urls(root: &Path, path: &Path, base: &Url) -> Result<(String, String)> {
    let relative = path.strip_prefix(root)?;
    let mut url = base.clone();
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| anyhow::anyhow!("invalid base URL"))?;
        segments.pop_if_empty();
        for component in relative.components() {
            let name = component
                .as_os_str()
                .to_str()
                .context("page path is not UTF-8")?;
            segments.push(name);
        }
    }
    let file_url = url.path().to_string();
    Ok((normalize_path(&file_url), file_url))
}
fn normalize_path(path: &str) -> String {
    let mut p = path.to_string();
    if p.to_ascii_lowercase().ends_with("/index.html") {
        p.truncate(p.len() - 10);
    } else if p.to_ascii_lowercase().ends_with(".html") {
        p.truncate(p.len() - 5);
    }
    if !p.starts_with('/') {
        p.insert(0, '/');
    }
    if !p.ends_with('/') {
        p.push('/');
    }
    p
}
fn is_page_path(path: &str) -> bool {
    let last = path.rsplit('/').next().unwrap_or("");
    !last.contains('.') || last.to_ascii_lowercase().ends_with(".html")
}
fn matches_pattern(url: &str, pattern: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => url.starts_with(prefix) && (!prefix.ends_with('/') || url != prefix),
        None => url == pattern,
    }
}

fn issue(code: &str, message: String, pages: Vec<String>, details: serde_json::Value) -> Issue {
    Issue {
        code: code.into(),
        severity: CheckLevel::Error,
        message,
        pages,
        details,
    }
}

// For each node that can reach a seed without passing through a sink, store
// the next node on a shortest path to one of the seeds. A seed points to itself.
fn reverse_paths(
    graph: &DiGraph<String, ()>,
    sinks: &BTreeSet<NodeIndex>,
    seeds: impl IntoIterator<Item = NodeIndex>,
) -> Vec<Option<NodeIndex>> {
    reachability::reverse_paths(
        graph.node_count(),
        seeds.into_iter().map(|seed| seed.index()),
        |node| {
            graph
                .neighbors_directed(NodeIndex::new(node), Direction::Incoming)
                .map(|previous| previous.index())
        },
        |node| sinks.contains(&NodeIndex::new(node)),
    )
    .into_iter()
    .map(|node| node.map(NodeIndex::new))
    .collect()
}

fn witness_path(next: &[Option<NodeIndex>], source: NodeIndex) -> Vec<NodeIndex> {
    let mut path = vec![source];
    let mut node = source;
    while let Some(successor) = next[node.index()] {
        if successor == node {
            break;
        }
        path.push(successor);
        node = successor;
    }
    path
}

fn value_to_json(value: &Value) -> Result<serde_json::Value> {
    Ok(match value {
        Value::Null => serde_json::Value::Null,
        Value::Bool(v) => (*v).into(),
        Value::Int64(v) => (*v).into(),
        Value::Float64(v) => serde_json::json!(v),
        Value::String(v) => v.as_str().into(),
        Value::List(items) => {
            serde_json::Value::Array(items.iter().map(value_to_json).collect::<Result<_>>()?)
        }
        Value::Map(map) => serde_json::Value::Object(
            map.iter()
                .map(|(k, v)| Ok((k.to_string(), value_to_json(v)?)))
                .collect::<Result<_>>()?,
        ),
        Value::Path { nodes, edges } => serde_json::json!({
            "nodes": nodes.iter().map(value_to_json).collect::<Result<Vec<_>>>()?,
            "edges": edges.iter().map(value_to_json).collect::<Result<Vec<_>>>()?
        }),
        other => serde_json::to_value(other)?,
    })
}
fn run(args: &Args) -> Result<Report> {
    let root = fs::canonicalize(&args.site).context("cannot open site directory")?;
    if !root.is_dir() {
        bail!("site path is not a directory");
    }
    let config: Config = match &args.config {
        Some(path) => {
            serde_yaml::from_str(&fs::read_to_string(path).context("cannot read config")?)
                .map_err(|error| config_error(format!("invalid YAML configuration: {error}")))?
        }
        None => Config::default(),
    };
    for flow in &config.flows {
        if flow.sources.is_empty() || flow.sinks.is_empty() {
            return Err(config_error(format!(
                "flow {} must define sources and sinks",
                flow.name
            )));
        }
        for pattern in &flow.sources {
            validate_pattern(pattern, false)?;
        }
        for pattern in &flow.sinks {
            validate_pattern(pattern, true)?;
        }
    }
    let mut origin = Url::parse(
        args.base_url
            .as_deref()
            .or(config.base_url.as_deref())
            .unwrap_or("https://crefy.invalid/"),
    )
    .map_err(|error| config_error(format!("invalid base_url: {error}")))?;
    if !matches!(origin.scheme(), "http" | "https") || origin.host_str().is_none() {
        return Err(config_error("base_url must be an HTTP(S) URL"));
    }
    origin.set_query(None);
    origin.set_fragment(None);
    if !origin.path().ends_with('/') {
        origin
            .path_segments_mut()
            .map_err(|_| anyhow::anyhow!("base_url must have a hierarchical path"))?
            .push("");
    }
    let mut candidates: BTreeMap<String, Vec<(PathBuf, String)>> = BTreeMap::new();
    for entry in WalkDir::new(&root).follow_links(false) {
        let entry = entry?;
        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("html"))
        {
            let (url, file_url) = page_urls(&root, entry.path(), &origin)?;
            candidates
                .entry(url)
                .or_default()
                .push((entry.path().to_path_buf(), file_url));
        }
    }
    let mut issues = Vec::new();
    let mut files = BTreeMap::new();
    for (url, mut choices) in candidates {
        choices.sort_by(|a, b| a.1.cmp(&b.1));
        if choices.len() > 1 {
            let paths: Vec<_> = choices
                .iter()
                .map(|(_, file_url)| file_url.clone())
                .collect();
            let mut finding = issue(
                "duplicate_route",
                format!("Multiple HTML files map to {url}; using {}", paths[0]),
                vec![url.clone()],
                serde_json::json!({"route": url, "files": paths, "selected": choices[0].1}),
            );
            finding.severity = CheckLevel::Warning;
            issues.push(finding);
        }
        files.insert(url, choices.remove(0));
    }
    if files.is_empty() {
        bail!("no HTML files found in {}", root.display());
    }
    let mut graph = DiGraph::<String, ()>::new();
    let nodes: BTreeMap<String, NodeIndex> = files
        .keys()
        .map(|url| (url.clone(), graph.add_node(url.clone())))
        .collect();
    let selector = Selector::parse("a[href], area[href]")
        .map_err(|e| anyhow::anyhow!("invalid selector: {e}"))?;
    let ignore_selectors = config
        .ignore_links_in
        .iter()
        .map(|value| {
            Selector::parse(value).map_err(|error| {
                config_error(format!("invalid ignore_links_in selector {value}: {error}"))
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let redirects =
        redirects::Redirects::read(&root).map_err(|error| config_error(format!("{error:#}")))?;
    let mut redirected = BTreeSet::new();
    let mut edges = BTreeSet::new();
    let mut analysis_edges = BTreeSet::new();
    let mut external_edges = BTreeSet::new();
    let mut missing = BTreeSet::new();
    for (source, (file, file_url)) in &files {
        let html = fs::read_to_string(file)
            .with_context(|| format!("cannot read {} as UTF-8", file.display()))?;
        let document = Html::parse_document(&html);
        let page_base = origin.join(file_url)?;
        let base_selector =
            Selector::parse("base[href]").map_err(|e| anyhow::anyhow!("invalid selector: {e}"))?;
        let page_base = document
            .select(&base_selector)
            .next()
            .and_then(|el| el.value().attr("href"))
            .and_then(|href| page_base.join(href).ok())
            .unwrap_or(page_base);
        for el in document.select(&selector) {
            let href = el.value().attr("href").unwrap_or("").trim();
            if href.is_empty() {
                continue;
            }
            let Ok(target) = page_base.join(href) else {
                continue;
            };
            let ignored = el.ancestors().filter_map(ElementRef::wrap).any(|ancestor| {
                ignore_selectors
                    .iter()
                    .any(|selector| selector.matches(&ancestor))
            });
            if target.origin() != origin.origin() {
                if !ignored && matches!(target.scheme(), "http" | "https") {
                    let mut external = target.clone();
                    external.set_fragment(None);
                    external_edges.insert((source.clone(), external.to_string()));
                }
                continue;
            }
            if !is_page_path(target.path()) {
                continue;
            }
            let base_path = origin.path();
            if base_path != "/"
                && target.path() != base_path.trim_end_matches('/')
                && !target.path().starts_with(base_path)
            {
                continue;
            }
            let original_path = normalize_path(target.path());
            let (target, was_redirected) = redirects.resolve(&target)?;
            if target.origin() != origin.origin() {
                if was_redirected && !nodes.contains_key(&original_path) {
                    redirected.insert((source.clone(), original_path, target.to_string()));
                }
                if !ignored && matches!(target.scheme(), "http" | "https") {
                    let mut external = target.clone();
                    external.set_fragment(None);
                    external_edges.insert((source.clone(), external.to_string()));
                }
                continue;
            }
            let target_path = normalize_path(target.path());
            if target.fragment().is_some() && target_path == *source {
                continue;
            }
            let target = target_path;
            if nodes.contains_key(&target) {
                if was_redirected && !nodes.contains_key(&original_path) {
                    redirected.insert((source.clone(), original_path, target.clone()));
                }
                if !ignored {
                    analysis_edges.insert((source.clone(), target.clone()));
                }
                edges.insert((source.clone(), target));
            } else {
                missing.insert((source.clone(), target));
            }
        }
    }
    for (source, target) in &analysis_edges {
        graph.add_edge(nodes[source], nodes[target], ());
    }
    for (source, original, target) in &redirected {
        if config.checks.redirected_links != CheckLevel::Off {
            let mut finding = issue(
                "redirected_link",
                format!("{source} links to {original}, redirected to {target}"),
                vec![source.clone(), original.clone()],
                serde_json::json!({"source": source, "target": original, "destination": target}),
            );
            finding.severity = config.checks.redirected_links;
            issues.push(finding);
        }
    }
    for (source, target) in &missing {
        issues.push(issue(
            "broken_link",
            format!("{source} links to missing page {target}"),
            vec![source.clone(), target.clone()],
            serde_json::json!({"source": source, "target": target}),
        ));
    }
    for component in kosaraju_scc(&graph) {
        let self_loop =
            component.len() == 1 && graph.find_edge(component[0], component[0]).is_some();
        if (component.len() > 1 || self_loop) && config.checks.navigation_cycles != CheckLevel::Off
        {
            let mut pages: Vec<_> = component.iter().map(|n| graph[*n].clone()).collect();
            pages.sort();
            let mut finding = issue(
                "navigation_cycle",
                format!("Pages are mutually reachable: {}", pages.join(", ")),
                pages,
                serde_json::json!({"meaning": "A cycle exists; it does not necessarily trap visitors."}),
            );
            finding.severity = config.checks.navigation_cycles;
            issues.push(finding);
        }
    }
    for flow in &config.flows {
        if flow.sources.is_empty() || flow.sinks.is_empty() {
            return Err(config_error(format!(
                "flow {} must define sources and sinks",
                flow.name
            )));
        }
        let matches = |url: &str, patterns: &[String]| {
            patterns.iter().any(|pattern| matches_pattern(url, pattern))
        };
        let mut graph = graph.clone();
        let external_patterns: Vec<_> = flow
            .sinks
            .iter()
            .filter(|pattern| {
                let url = pattern.strip_suffix('*').unwrap_or(pattern);
                Url::parse(url).is_ok_and(|url| {
                    matches!(url.scheme(), "http" | "https") && url.host_str().is_some()
                })
            })
            .collect();
        let mut external_nodes = BTreeMap::new();
        for (source, target) in &external_edges {
            if external_patterns
                .iter()
                .any(|pattern| matches_pattern(target, pattern))
            {
                let node = *external_nodes
                    .entry(target.clone())
                    .or_insert_with(|| graph.add_node(target.clone()));
                graph.add_edge(nodes[source], node, ());
            }
        }
        let mut sinks: Vec<_> = nodes
            .iter()
            .filter(|(u, _)| matches(u, &flow.sinks))
            .map(|(_, n)| *n)
            .collect();
        sinks.extend(external_nodes.values().copied());
        let sources: Vec<_> = nodes
            .iter()
            .filter(|(u, _)| matches(u, &flow.sources))
            .collect();
        if sources.is_empty() {
            return Err(config_error(format!(
                "flow {} matches no source pages",
                flow.name
            )));
        }
        if sinks.is_empty() && external_patterns.is_empty() {
            return Err(config_error(format!(
                "flow {} matches no sink pages",
                flow.name
            )));
        }
        let sink_set: BTreeSet<_> = sinks.iter().copied().collect();
        let dead_seeds = graph.node_indices().filter(|n| {
            !sink_set.contains(n)
                && graph
                    .neighbors_directed(*n, Direction::Outgoing)
                    .next()
                    .is_none()
        });
        let to_dead_end = reverse_paths(&graph, &sink_set, dead_seeds);
        let mut reachable: BTreeSet<_> = sinks.iter().map(|n| n.index()).collect();
        let mut queue: VecDeque<_> = sinks.into_iter().collect();
        while let Some(node) = queue.pop_front() {
            for edge in graph.edges_directed(node, Direction::Incoming) {
                let prev = edge.source();
                if reachable.insert(prev.index()) {
                    queue.push_back(prev);
                }
            }
        }
        for (url, node) in &sources {
            if !reachable.contains(&node.index()) {
                issues.push(issue(
                    "unreachable_sink",
                    format!("Flow {}: {url} cannot reach any configured sink", flow.name),
                    vec![url.to_string()],
                    serde_json::json!({"flow": flow.name, "sinks": flow.sinks}),
                ));
            }
            if to_dead_end[node.index()].is_some() {
                let path: Vec<_> = witness_path(&to_dead_end, **node)
                    .iter()
                    .map(|n| graph[*n].clone())
                    .collect();
                issues.push(issue(
                    "flow_dead_end",
                    format!(
                        "Flow {}: {url} can reach a dead end without reaching a sink",
                        flow.name
                    ),
                    path.clone(),
                    serde_json::json!({"flow": flow.name, "path": path}),
                ));
            }
        }
        if config.checks.flow_cycles != CheckLevel::Off {
            for cycle_nodes in cycles::elementary(&graph, &sink_set) {
                let to_cycle = reverse_paths(&graph, &sink_set, cycle_nodes.iter().copied());
                let affected: Vec<_> = sources
                    .iter()
                    .filter(|(_, node)| to_cycle[node.index()].is_some())
                    .collect();
                if affected.is_empty() {
                    continue;
                }
                let route = witness_path(&to_cycle, *affected[0].1);
                let path: Vec<_> = route.iter().map(|n| graph[*n].clone()).collect();
                let cycle: Vec<_> = cycle_nodes.iter().map(|n| graph[*n].clone()).collect();
                let source_urls: Vec<_> = affected.iter().map(|(url, _)| (*url).clone()).collect();
                let mut finding = issue(
                    "flow_cycle",
                    format!(
                        "Flow {}: {} sources can reach a cycle",
                        flow.name,
                        source_urls.len()
                    ),
                    path.clone(),
                    serde_json::json!({"flow": flow.name, "path": path, "cycle": cycle, "sources": source_urls}),
                );
                finding.severity = config.checks.flow_cycles;
                issues.push(finding);
            }
        }
    }
    let db = GrafeoDB::new_in_memory();
    let mut db_nodes = BTreeMap::new();
    for url in nodes.keys().chain(missing.iter().map(|(_, target)| target)) {
        if !db_nodes.contains_key(url) {
            let id = db.create_node_with_props(
                &["Page"],
                [
                    ("url", Value::from(url.as_str())),
                    ("exists", Value::from(nodes.contains_key(url))),
                ],
            )?;
            db_nodes.insert(url.clone(), id);
        }
    }
    for (source, target) in edges.iter().chain(missing.iter()) {
        db.create_edge(db_nodes[source], db_nodes[target], "LINKS_TO")?;
    }
    let session = db.session_with_identity(
        Identity::new("crefy-query", [Role::ReadOnly]).with_external_access(false),
    );
    for query in &config.queries {
        if session
            .statement_writes(&query.cypher, "cypher")
            .map_err(|error| {
                config_error(format!("invalid Cypher in query {}: {error}", query.name))
            })?
        {
            return Err(config_error(format!(
                "query {} must be read-only",
                query.name
            )));
        }
        let result = session
            .execute_language(&query.cypher, "cypher", None)
            .map_err(|error| {
                config_error(format!("failed Cypher query {}: {error}", query.name))
            })?;
        if result.columns.is_empty() {
            return Err(config_error(format!(
                "query {} must return columns",
                query.name
            )));
        }
        if result.columns.iter().collect::<BTreeSet<_>>().len() != result.columns.len() {
            return Err(config_error(format!(
                "query {} returns duplicate column names; use unique aliases",
                query.name
            )));
        }
        for row in result.rows() {
            let mut values = serde_json::Map::new();
            for (name, value) in result.columns.iter().zip(row) {
                values.insert(name.clone(), value_to_json(value)?);
            }
            issues.push(issue(
                "custom_query",
                query.message.clone(),
                vec![],
                serde_json::json!({"query": query.name, "row": values}),
            ));
        }
    }
    issues.sort_by(|a, b| (&a.code, &a.pages, &a.message).cmp(&(&b.code, &b.pages, &b.message)));
    Ok(Report {
        schema_version: 1,
        pages: nodes.len(),
        links: edges.len(),
        issues,
    })
}
fn main() {
    let args = Args::parse();
    match run(&args).and_then(|mut report| {
        let accepted = apply_baseline(&args, &mut report)?;
        let output = if args.human {
            let mut out = format!(
                "{} pages, {} links, {} issues\n",
                report.pages,
                report.links,
                report.issues.len()
            );
            for i in &report.issues {
                let severity = match i.severity {
                    CheckLevel::Error => "error",
                    CheckLevel::Warning => "warning",
                    CheckLevel::Off => unreachable!("disabled checks do not emit issues"),
                };
                out.push_str(&format!("\n[{severity}] [{}] {}\n", i.code, i.message));
                if !i.details.is_null() {
                    out.push_str(&format!("  {}\n", i.details));
                }
            }
            out
        } else {
            format!("{}\n", serde_json::to_string_pretty(&report)?)
        };
        if let Some(path) = &args.output {
            fs::write(path, output)?;
        } else {
            print!("{output}");
        }
        Ok(report.issues.iter().any(|issue| {
            issue.severity == CheckLevel::Error
                && (issue.code == "stale_baseline_entry"
                    || !accepted.contains(&baseline_key(issue)))
        }))
    }) {
        Ok(false) => {}
        Ok(true) => std::process::exit(1),
        Err(e) => {
            if let (Some(path), Some(error)) = (&args.output, e.downcast_ref::<ConfigError>()) {
                let report = Report {
                    schema_version: 1,
                    pages: 0,
                    links: 0,
                    issues: vec![issue(
                        "config_error",
                        error.to_string(),
                        vec![],
                        serde_json::json!({"error": error.to_string()}),
                    )],
                };
                let output = if args.human {
                    format!(
                        "0 pages, 0 links, 1 issues\n\n[error] [config_error] {}\n",
                        error
                    )
                } else {
                    format!(
                        "{}\n",
                        serde_json::to_string_pretty(&report).expect("report is serializable")
                    )
                };
                if let Err(write_error) = fs::write(path, output) {
                    eprintln!("crefy: cannot write report: {write_error}");
                }
            }
            eprintln!("crefy: {e:#}");
            std::process::exit(2);
        }
    }
}

#[cfg(kani)]
mod verification {
    use super::matches_pattern;

    // Cover exact matches, prefix wildcards, a non-matching prefix, and the
    // wildcard for all paths over three representative URLs.
    #[kani::proof]
    #[kani::unwind(24)]
    fn flow_patterns_match_expected_paths() {
        let path_index: u8 = kani::any();
        let pattern_index: u8 = kani::any();
        kani::assume(path_index < 3);
        kani::assume(pattern_index < 4);
        let path = match path_index {
            0 => "/",
            1 => "/courses/",
            _ => "/courses/one/",
        };
        let pattern = match pattern_index {
            0 => "/",
            1 => "/courses/*",
            2 => "/other/*",
            _ => "*",
        };
        let expected = pattern_index == 3
            || (pattern_index == 0 && path_index == 0)
            || (pattern_index == 1 && path_index == 2);
        assert_eq!(matches_pattern(path, pattern), expected);
    }
}

#[cfg(test)]
mod pattern_tests {
    use super::{matches_pattern, validate_pattern};
    #[test]
    fn prefix_requires_a_descendant_for_slash_star() {
        assert!(!matches_pattern("/x/", "/x/*"));
        assert!(matches_pattern("/x/a/", "/x/*"));
        assert!(matches_pattern("/", "*"));
        assert!(matches_pattern("/x/", "/x*"));
    }
    #[test]
    fn validates_flow_patterns() {
        for valid in ["*", "/", "/x/*", "https://example.com/buy/*"] {
            assert!(validate_pattern(valid, true).is_ok(), "{valid}");
        }
        for invalid in ["", "relative", "/x/*/y", "ftp://example.com/", "https://"] {
            assert!(validate_pattern(invalid, true).is_err(), "{invalid}");
        }
        assert!(validate_pattern("https://example.com/", false).is_err());
    }
}
