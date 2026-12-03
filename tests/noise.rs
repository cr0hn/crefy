use std::{fs, path::Path, process::Command};

fn fixture() -> tempfile::TempDir {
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
        "<a href='/'>Home</a><a href='/sale/'>Sale</a>",
    )
    .unwrap();
    fs::write(site.path().join("sale/index.html"), "<h1>Sale</h1>").unwrap();
    site
}

fn analyze(site: &Path, config: &str, extra: &[&str]) -> std::process::Output {
    let path = site.join("crefy.yaml");
    fs::write(&path, config).unwrap();
    Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site)
        .arg("--config")
        .arg(path)
        .args(extra)
        .output()
        .unwrap()
}

const FLOW: &str = "flows:\n  - name: sales\n    sources: ['/course/']\n    sinks: ['/sale/']\n";

#[test]
fn cycle_defaults_remain_errors_and_fail_ci() {
    let site = fixture();
    let output = analyze(site.path(), FLOW, &[]);
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    for code in ["navigation_cycle", "flow_cycle"] {
        let finding = report["issues"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["code"] == code)
            .unwrap();
        assert_eq!(finding["severity"], "error");
    }
}

#[test]
fn warnings_remain_visible_without_failing_ci() {
    let site = fixture();
    let config = format!("checks:\n  navigation_cycles: warning\n  flow_cycles: warning\n{FLOW}");
    let output = analyze(site.path(), &config, &[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["issues"].as_array().unwrap().len(), 2);
    assert!(report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .all(|i| i["severity"] == "warning"));
    let human = analyze(site.path(), &config, &["--human"]);
    assert_eq!(human.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&human.stdout).contains("[warning] [navigation_cycle]"));
}

#[test]
fn suppressed_cycles_do_not_remove_graph_edges_or_hide_other_errors() {
    let site = fixture();
    let config = format!("checks:\n  navigation_cycles: off\n  flow_cycles: off\n{FLOW}");
    let output = analyze(site.path(), &config, &[]);
    assert_eq!(output.status.code(), Some(0));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["links"], 3);
    assert!(report["issues"].as_array().unwrap().is_empty());

    fs::write(
        site.path().join("index.html"),
        "<a href='/course/'>Course</a><a href='/missing/'>Missing</a>",
    )
    .unwrap();
    let output = analyze(site.path(), &config, &[]);
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .any(|i| i["code"] == "broken_link" && i["severity"] == "error"));
}

#[test]
fn invalid_cycle_level_fails_configuration() {
    let site = fixture();
    let output = analyze(site.path(), "checks:\n  navigation_cycles: silent\n", &[]);
    assert_eq!(output.status.code(), Some(2));
}
