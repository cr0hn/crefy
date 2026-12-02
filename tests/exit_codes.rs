use std::{fs, path::Path, process::Command};

fn run(site: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(site)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn clean_site_prints_json_and_exits_successfully() {
    let site = tempfile::tempdir().unwrap();
    fs::write(site.path().join("index.html"), "<h1>Home</h1>").unwrap();

    let output = run(site.path(), &[]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema_version"], 1);
    assert!(report["issues"].as_array().unwrap().is_empty());
}

#[test]
fn issues_exit_one_and_output_flag_writes_report() {
    let site = tempfile::tempdir().unwrap();
    let report_file = site.path().join("report.json");
    fs::write(
        site.path().join("index.html"),
        "<a href='/missing/'>Missing</a>",
    )
    .unwrap();

    let output = run(site.path(), &["--output", report_file.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(report_file).unwrap()).unwrap();
    assert!(report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .any(|issue| issue["code"] == "broken_link"));
}

#[test]
fn invalid_input_exits_two_and_reports_error_to_stderr() {
    let site = tempfile::tempdir().unwrap();
    fs::write(site.path().join("index.html"), "<h1>Home</h1>").unwrap();
    fs::write(site.path().join("invalid.yaml"), "unknown_field: true\n").unwrap();

    for output in [
        run(&site.path().join("missing"), &[]),
        run(
            site.path(),
            &[
                "--config",
                site.path().join("invalid.yaml").to_str().unwrap(),
            ],
        ),
    ] {
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
