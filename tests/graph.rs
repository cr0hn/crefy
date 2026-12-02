use std::{fs, process::Command};

#[test]
fn resolves_links_from_html_files_and_encoded_paths() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("café lessons")).unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='café lessons/'>Lessons</a><a href='course.html'>Course</a>",
    )
    .unwrap();
    fs::write(
        site.path().join("course.html"),
        "<a href='café lessons/'>Lessons</a>",
    )
    .unwrap();
    fs::write(
        site.path().join("café lessons/index.html"),
        "<h1>Lessons</h1>",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["pages"], 3);
    assert_eq!(report["links"], 3);
}

#[test]
fn recognizes_case_insensitive_html_extensions() {
    let site = tempfile::tempdir().unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='/sale.HTML'>Sale</a>",
    )
    .unwrap();
    fs::write(site.path().join("sale.HTML"), "<h1>Sale</h1>").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["links"], 1);
}

#[test]
fn flow_reports_counterexamples_even_when_sink_is_reachable() {
    let site = tempfile::tempdir().unwrap();
    for name in ["sale", "dead", "loop-a", "loop-b"] {
        fs::create_dir(site.path().join(name)).unwrap();
    }
    fs::write(
        site.path().join("index.html"),
        "<a href='/sale/'>Sale</a><a href='/dead/'>Dead</a><a href='/loop-a/'>Loop</a>",
    )
    .unwrap();
    fs::write(
        site.path().join("sale/index.html"),
        "<a href='/dead/'>Ignored after sink</a>",
    )
    .unwrap();
    fs::write(site.path().join("dead/index.html"), "<h1>Dead end</h1>").unwrap();
    fs::write(
        site.path().join("loop-a/index.html"),
        "<a href='/loop-b/'>Next</a>",
    )
    .unwrap();
    fs::write(
        site.path().join("loop-b/index.html"),
        "<a href='/loop-a/'>Back</a>",
    )
    .unwrap();
    let config = site.path().join("config.yaml");
    fs::write(
        &config,
        "flows:\n  - name: sales\n    sources: ['/', '/sale/']\n    sinks: ['/sale/']\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let issues = report["issues"].as_array().unwrap();
    assert!(!issues
        .iter()
        .any(|issue| issue["code"] == "unreachable_sink"));
    let dead = issues
        .iter()
        .find(|issue| issue["code"] == "flow_dead_end")
        .unwrap();
    assert_eq!(dead["details"]["path"], serde_json::json!(["/", "/dead/"]));
    let cycle = issues
        .iter()
        .find(|issue| issue["code"] == "flow_cycle")
        .unwrap();
    assert_eq!(cycle["details"]["path"][0], "/");
    let cycle_path = cycle["details"]["cycle"].as_array().unwrap();
    assert_eq!(cycle_path.first(), cycle_path.last());
    assert!(cycle_path.len() >= 3);
    assert_eq!(
        issues
            .iter()
            .filter(|issue| issue["code"] == "flow_dead_end")
            .count(),
        1
    );
    assert_eq!(
        issues
            .iter()
            .filter(|issue| issue["code"] == "flow_cycle")
            .count(),
        1
    );
}

#[test]
fn flow_reports_unreachable_sink_and_self_loop() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("sale")).unwrap();
    fs::write(site.path().join("index.html"), "<a href='/'>Loop</a>").unwrap();
    fs::write(site.path().join("sale/index.html"), "<h1>Sale</h1>").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(
        &config,
        "flows:\n  - name: sales\n    sources: ['/']\n    sinks: ['/sale/']\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site.path())
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let issues = report["issues"].as_array().unwrap();
    assert!(issues
        .iter()
        .any(|issue| issue["code"] == "unreachable_sink"));
    let cycle = issues
        .iter()
        .find(|issue| issue["code"] == "flow_cycle")
        .unwrap();
    assert_eq!(cycle["details"]["cycle"], serde_json::json!(["/", "/"]));
}
