use std::{fs, process::Command};

#[test]
fn reports_graph_issues_and_custom_cypher() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("course")).unwrap();
    fs::create_dir(site.path().join("sale")).unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='/course/'>Course</a>",
    )
    .unwrap();
    fs::write(
        site.path().join("course/index.html"),
        "<a href='/'>Home</a><a href='/missing/'>Missing</a>",
    )
    .unwrap();
    fs::write(site.path().join("sale/index.html"), "<h1>Sale</h1>").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(&config, "flows:\n  - name: sales\n    sources: ['/course/']\n    sinks: ['/sale/']\nqueries:\n  - name: leaves\n    message: Leaf page\n    cypher: MATCH (p:Page) WHERE p.url = '/sale/' RETURN p.url AS url\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let issues = report["issues"].as_array().unwrap();
    for code in [
        "broken_link",
        "navigation_cycle",
        "unreachable_sink",
        "custom_query",
    ] {
        assert!(
            issues.iter().any(|issue| issue["code"] == code),
            "missing {code}: {issues:?}"
        );
    }
}

#[test]
fn clean_site_passes() {
    let site = tempfile::tempdir().unwrap();
    fs::write(site.path().join("index.html"), "<h1>Hello</h1>").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .output()
        .unwrap();
    assert!(output.status.success());
}

#[test]
fn redirects_resolve_before_reporting_missing_links() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir_all(site.path().join("new/item")).unwrap();
    fs::write(site.path().join("new/item/index.html"), "<h1>Item</h1>").unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='/old/item'>Old</a><a href='/gone/'>Gone</a>",
    )
    .unwrap();
    fs::write(
        site.path().join("_redirects"),
        "/old/* /new/:splat 301\n/old/* /missing/:splat 302\n/gone/ /absent/ 301\n",
    )
    .unwrap();
    let config = site.path().join("config.yaml");
    fs::write(&config, "checks:\n  redirected_links: warning\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let issues = report["issues"].as_array().unwrap();
    assert!(issues.iter().any(|i| i["code"] == "redirected_link"
        && i["severity"] == "warning"
        && i["pages"] == serde_json::json!(["/", "/old/item/"])));
    assert!(issues
        .iter()
        .any(|i| i["code"] == "broken_link" && i["pages"] == serde_json::json!(["/", "/absent/"])));
    assert!(!issues
        .iter()
        .any(|i| i["code"] == "broken_link" && i["pages"][1] == "/old/item/"));
}

#[test]
fn redirected_links_are_off_by_default_and_unsupported_status_is_rejected() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("new")).unwrap();
    fs::write(site.path().join("new/index.html"), "New").unwrap();
    fs::write(site.path().join("index.html"), "<a href='/old/'>Old</a>").unwrap();
    fs::write(site.path().join("_redirects"), "/old/ /new/ 301\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(report["issues"].as_array().unwrap().is_empty());
    fs::write(site.path().join("_redirects"), "/old/ /new/ 200\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsupported _redirects rule"));
}

#[test]
fn ignores_selected_navigation_but_checks_its_broken_links_and_groups_cycles() {
    let site = tempfile::tempdir().unwrap();
    for page in ["a", "b", "source", "sink"] {
        fs::create_dir(site.path().join(page)).unwrap();
    }
    fs::write(
        site.path().join("index.html"),
        "<header><a href='/a/'>A</a><a href='/missing/'>Missing</a></header><a href='/a/'>A</a>",
    )
    .unwrap();
    fs::write(site.path().join("source/index.html"), "<a href='/a/'>A</a>").unwrap();
    fs::write(
        site.path().join("a/index.html"),
        "<a href='/b/'>B</a><nav><a href='/'>Home</a></nav>",
    )
    .unwrap();
    fs::write(site.path().join("b/index.html"), "<a href='/a/'>A</a>").unwrap();
    fs::write(site.path().join("sink/index.html"), "Sink").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(&config, "ignore_links_in: [header, nav]\nflows:\n  - name: journey\n    sources: ['/', '/source/']\n    sinks: ['/sink/']\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let issues = report["issues"].as_array().unwrap();
    assert!(issues
        .iter()
        .any(|i| i["code"] == "broken_link" && i["pages"][1] == "/missing/"));
    let cycles: Vec<_> = issues
        .iter()
        .filter(|i| i["code"] == "flow_cycle")
        .collect();
    assert_eq!(cycles.len(), 1, "{cycles:?}");
    assert_eq!(
        cycles[0]["details"]["sources"],
        serde_json::json!(["/", "/source/"])
    );
    let nav: Vec<_> = issues
        .iter()
        .filter(|i| i["code"] == "navigation_cycle")
        .collect();
    assert_eq!(nav.len(), 1);
    assert_eq!(nav[0]["pages"], serde_json::json!(["/a/", "/b/"]));
}

#[test]
fn groups_distinct_cycles_in_the_same_component_separately() {
    let site = tempfile::tempdir().unwrap();
    for page in ["a", "b", "c", "sink"] {
        fs::create_dir(site.path().join(page)).unwrap();
    }
    fs::write(site.path().join("index.html"), "<a href='/a/'>A</a>").unwrap();
    fs::write(
        site.path().join("a/index.html"),
        "<a href='/b/'>B</a><a href='/c/'>C</a>",
    )
    .unwrap();
    fs::write(site.path().join("b/index.html"), "<a href='/a/'>A</a>").unwrap();
    fs::write(site.path().join("c/index.html"), "<a href='/a/'>A</a>").unwrap();
    fs::write(site.path().join("sink/index.html"), "Sink").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(
        &config,
        "flows:\n  - name: journey\n    sources: ['/']\n    sinks: ['/sink/']\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let cycles: Vec<_> = report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["code"] == "flow_cycle")
        .collect();
    assert_eq!(cycles.len(), 2, "{cycles:?}");
}

#[test]
fn duplicate_routes_warn_and_keep_lexicographically_first_file() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir_all(site.path().join("en/404")).unwrap();
    fs::write(site.path().join("index.html"), "<a href='/en/404/'>404</a>").unwrap();
    fs::write(
        site.path().join("en/404.html"),
        "<a href='/missing/'>Missing</a>",
    )
    .unwrap();
    fs::write(site.path().join("en/404/index.html"), "<h1>Other</h1>").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let issues = report["issues"].as_array().unwrap();
    assert!(issues.iter().any(|i| i["code"] == "duplicate_route"
        && i["severity"] == "warning"
        && i["pages"] == serde_json::json!(["/en/404/"])));
    assert!(issues.iter().any(|i| i["code"] == "broken_link"
        && i["pages"] == serde_json::json!(["/en/404/", "/missing/"])));
}

#[test]
fn baseline_accepts_known_issues_fails_new_and_stale_entries_and_updates() {
    let site = tempfile::tempdir().unwrap();
    let index = site.path().join("index.html");
    let baseline = site.path().join("baseline.json");
    fs::write(&index, "<a href='/old/'>Old</a>").unwrap();
    let run = |update: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_crefy"));
        cmd.arg(site.path()).arg("--baseline").arg(&baseline);
        if update {
            cmd.arg("--update-baseline");
        }
        cmd.output().unwrap()
    };
    assert!(run(true).status.success());
    let known = run(false);
    assert!(known.status.success());
    let report: serde_json::Value = serde_json::from_slice(&known.stdout).unwrap();
    assert!(report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .any(|i| i["code"] == "broken_link"));
    fs::write(&index, "<a href='/new/'>New</a>").unwrap();
    let changed = run(false);
    assert_eq!(changed.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&changed.stdout).unwrap();
    assert!(report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .any(|i| i["code"] == "stale_baseline_entry"));
    assert!(run(true).status.success());
    assert!(run(false).status.success());
}

#[test]
fn baseline_distinguishes_custom_query_rows() {
    let site = tempfile::tempdir().unwrap();
    let index = site.path().join("index.html");
    let config = site.path().join("config.yaml");
    let baseline = site.path().join("baseline.json");
    fs::write(&index, "<a href='/one/'>One</a>").unwrap();
    fs::write(&config, "queries:\n  - name: missing\n    message: Missing\n    cypher: MATCH (p:Page) WHERE p.exists = false RETURN p.url AS url\n").unwrap();
    let run = |update: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_crefy"));
        cmd.arg(site.path())
            .arg("--config")
            .arg(&config)
            .arg("--baseline")
            .arg(&baseline);
        if update {
            cmd.arg("--update-baseline");
        }
        cmd.output().unwrap()
    };
    assert!(run(true).status.success());
    fs::write(&index, "<a href='/two/'>Two</a>").unwrap();
    let result = run(false);
    assert_eq!(result.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    let issues = report["issues"].as_array().unwrap();
    assert!(issues
        .iter()
        .any(|i| i["code"] == "custom_query" && i["details"]["row"]["url"] == "/two/"));
    assert!(issues
        .iter()
        .any(|i| i["code"] == "stale_baseline_entry"
            && i["details"]["key"]["code"] == "custom_query"));
}

#[test]
fn external_urls_and_prefixes_are_terminal_flow_sinks() {
    let site = tempfile::tempdir().unwrap();
    fs::write(site.path().join("index.html"), "<a href='https://app.example.com/buy/order'>Buy</a><a href='https://outside.example.com/'>Other</a>").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(&config, "flows:\n  - name: purchase\n    sources: ['/']\n    sinks: ['https://app.example.com/buy/*']\n").unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_crefy"))
            .arg(site.path())
            .arg("--config")
            .arg(&config)
            .output()
            .unwrap()
    };
    let result = run();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["pages"], 1);
    assert!(report["issues"].as_array().unwrap().is_empty());
    fs::write(&config, "flows:\n  - name: purchase\n    sources: ['/']\n    sinks: ['https://app.example.com/buy/order']\n").unwrap();
    assert!(run().status.success());
}

#[test]
fn unlinked_external_sink_is_unreachable_and_other_flows_ignore_it() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("done")).unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='/done/'>Done</a><a href='https://app.example.com/a'>A</a>",
    )
    .unwrap();
    fs::write(site.path().join("done/index.html"), "Done").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(&config, "flows:\n  - name: unmatched\n    sources: ['/']\n    sinks: ['https://app.example.com/b/*']\n  - name: internal\n    sources: ['/']\n    sinks: ['/done/']\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let issues = report["issues"].as_array().unwrap();
    assert!(issues
        .iter()
        .any(|i| i["code"] == "unreachable_sink" && i["details"]["flow"] == "unmatched"));
    assert!(!issues
        .iter()
        .any(|i| i["code"] == "flow_dead_end" && i["details"]["flow"] == "internal"));
}

#[test]
fn base_url_cli_overrides_yaml_origin_and_prefix() {
    let site = tempfile::tempdir().unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='https://staging.example/docs/missing/'>Missing</a>",
    )
    .unwrap();
    let config = site.path().join("config.yaml");
    fs::write(&config, "base_url: https://production.example/\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .arg("--base-url")
        .arg("https://staging.example/docs/")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .any(|i| i["code"] == "broken_link"
            && i["pages"] == serde_json::json!(["/docs/", "/docs/missing/"])));
}

#[test]
fn configuration_failures_write_reports_with_exit_two() {
    let site = tempfile::tempdir().unwrap();
    fs::write(site.path().join("index.html"), "Home").unwrap();
    let config = site.path().join("config.yaml");
    let report_path = site.path().join("report.json");
    for contents in [
        "flows:\n  - name: bad\n    sources: ['/missing/']\n    sinks: ['/']\n",
        "flows:\n  - name: bad\n    sources: ['/']\n    sinks: ['/missing/']\n",
        "flows:\n  - name: bad\n    sources: ['relative']\n    sinks: ['/']\n",
        "flows:\n  - name: bad\n    sources: ['/']\n    sinks: ['/foo/*/bar']\n",
    ] {
        fs::write(&config, contents).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
            .arg(site.path())
            .arg("--config")
            .arg(&config)
            .arg("--output")
            .arg(&report_path)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{contents}");
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(&report_path).unwrap()).unwrap();
        assert!(report["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["code"] == "config_error" && i["severity"] == "error"));
        fs::remove_file(&report_path).unwrap();
    }
}

#[test]
fn wildcard_prefix_excludes_the_directory_itself() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir_all(site.path().join("x/child")).unwrap();
    fs::create_dir(site.path().join("sink")).unwrap();
    fs::write(site.path().join("x/index.html"), "Index").unwrap();
    fs::write(site.path().join("x/child/index.html"), "Child").unwrap();
    fs::write(site.path().join("sink/index.html"), "Sink").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(
        &config,
        "flows:\n  - name: test\n    sources: ['/x/*']\n    sinks: ['/sink/']\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let sources: Vec<_> = report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["code"] == "unreachable_sink")
        .map(|i| i["pages"][0].as_str().unwrap())
        .collect();
    assert_eq!(sources, vec!["/x/child/"]);
}
