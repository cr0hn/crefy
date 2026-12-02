use std::{fs, process::Command};

#[test]
fn custom_queries_can_inspect_broken_links() {
    let site = tempfile::tempdir().unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='/missing/'>Missing</a>",
    )
    .unwrap();
    let config = site.path().join("crefy.yaml");
    fs::write(&config, "queries:\n  - name: broken\n    message: Broken target\n    cypher: MATCH (source:Page)-[:LINKS_TO]->(target:Page) WHERE target.exists = false RETURN source.url AS source, target.url AS target\n").unwrap();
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
    let issue = report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .find(|issue| issue["code"] == "custom_query")
        .unwrap();
    assert_eq!(issue["details"]["row"]["source"], "/");
    assert_eq!(issue["details"]["row"]["target"], "/missing/");
}

#[test]
fn mutating_queries_are_rejected() {
    let site = tempfile::tempdir().unwrap();
    fs::write(site.path().join("index.html"), "<h1>Home</h1>").unwrap();
    let config = site.path().join("crefy.yaml");
    fs::write(&config, "queries:\n  - name: mutation\n    message: Mutation\n    cypher: |\n      CREATE (:Page {url: '/injected/'}) RETURN 1 AS value\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("read-only"));
}

#[test]
fn cypher_can_traverse_multiple_hops() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("middle")).unwrap();
    fs::create_dir(site.path().join("end")).unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='/middle/'>Middle</a>",
    )
    .unwrap();
    fs::write(
        site.path().join("middle/index.html"),
        "<a href='/end/'>End</a>",
    )
    .unwrap();
    fs::write(site.path().join("end/index.html"), "<h1>End</h1>").unwrap();
    let config = site.path().join("crefy.yaml");
    for (quantifier, expected) in [("*2", vec!["/end/"]), ("*1..", vec!["/middle/", "/end/"])] {
        let yaml = format!("queries:\n  - name: paths\n    message: Reachable destination\n    cypher: MATCH (source:Page)-[:LINKS_TO{quantifier}]->(target:Page) WHERE source.url = '/' RETURN target.url AS target\n");
        fs::write(&config, yaml).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
            .arg(site.path())
            .arg("--config")
            .arg(&config)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(1),
            "{quantifier}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let issues = report["issues"].as_array().unwrap();
        for target in expected {
            assert!(
                issues.iter().any(|issue| issue["code"] == "custom_query"
                    && issue["details"]["row"]["target"] == target),
                "{quantifier} missing {target}: {issues:?}"
            );
        }
    }
}

#[test]
fn cypher_cannot_read_external_files() {
    let site = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(site.path().join("index.html"), "<h1>Home</h1>").unwrap();
    let external_file = outside.path().join("external.csv");
    fs::write(&external_file, "name\nsecret_marker\n").unwrap();
    let config = site.path().join("crefy.yaml");
    let yaml = format!("queries:\n  - name: external\n    message: External file\n    cypher: |\n      LOAD CSV WITH HEADERS FROM '{}' AS row RETURN row.name AS name\n", external_file.display());
    fs::write(&config, yaml).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(2),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("secret_marker"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("external access"));
}
