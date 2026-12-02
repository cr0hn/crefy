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
