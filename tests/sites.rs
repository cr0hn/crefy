//! Hand-authored representative build outputs, not snapshots of real sites.

use std::{path::PathBuf, process::Command};

fn analyze(fixture: &str) -> serde_json::Value {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture);
    let output = Command::new(env!("CARGO_BIN_EXE_crefy"))
        .arg(&root)
        .arg("--config")
        .arg(root.join("crefy.yaml"))
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn hugo_style_subpath_build_reports_missing_page_and_cycle_with_an_exit() {
    let report = analyze("hugo");
    assert_eq!(report["pages"], 5);
    assert_eq!(report["links"], 6);
    let issues = report["issues"].as_array().unwrap();
    assert!(issues.iter().any(|issue| issue["code"] == "broken_link"
        && issue["details"]["source"] == "/academy/"
        && issue["details"]["target"] == "/academy/retired/"));
    assert!(issues.iter().any(|issue| issue["code"] == "custom_query"
        && issue["details"]["row"]["url"] == "/academy/retired/"));
    let cycle = issues
        .iter()
        .find(|issue| issue["code"] == "flow_cycle")
        .expect("a cycle with an exit is still a possible non-terminating path");
    assert_eq!(cycle["details"]["flow"], "course-to-enrollment");
    let path = cycle["details"]["cycle"].as_array().unwrap();
    assert_eq!(path.first(), path.last());
    assert!(!issues
        .iter()
        .any(|issue| issue["code"] == "unreachable_sink"));
    assert!(!issues
        .iter()
        .any(|issue| issue["details"]["flow"] == "blog-to-enrollment"));
}

#[test]
fn astro_style_meta_refresh_is_not_counted_as_a_navigation_edge() {
    let report = analyze("astro");
    assert_eq!(report["pages"], 4);
    assert_eq!(report["links"], 2);
    let issues = report["issues"].as_array().unwrap();
    assert!(
        issues
            .iter()
            .any(|issue| issue["code"] == "broken_link"
                && issue["details"]["target"] == "/not-found/")
    );
    assert!(issues
        .iter()
        .any(|issue| issue["code"] == "unreachable_sink"
            && issue["details"]["flow"] == "home-to-destination"));
    assert!(issues.iter().any(|issue| issue["code"] == "flow_dead_end"
        && issue["details"]["flow"] == "home-to-destination"
        && issue["details"]["path"] == serde_json::json!(["/", "/old/"])));
    assert!(!issues
        .iter()
        .any(|issue| issue["details"]["flow"] == "guide-to-destination"));
}
