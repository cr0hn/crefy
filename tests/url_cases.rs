use std::{fs, path::Path, process::Command};

fn analyze(site: &Path, config: Option<&Path>) -> serde_json::Value {
    let mut command = Command::new(env!("CARGO_BIN_EXE_crefy"));
    command.arg(site);
    if let Some(config) = config {
        command.args(["--config", config.to_str().unwrap()]);
    }
    let output = command.output().unwrap();
    assert!(
        matches!(output.status.code(), Some(0 | 1)),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn subpath_build_resolves_relative_and_absolute_links_and_ignores_outside_scope() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("course")).unwrap();
    fs::write(site.path().join("index.html"), "<a href='course/'>Relative</a><a href='/docs/course/'>Root relative</a><a href='https://example.com/docs/course/'>Absolute</a><a href='/outside/'>Outside</a>").unwrap();
    fs::write(site.path().join("course/index.html"), "<h1>Course</h1>").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(
        &config,
        "base_url: https://example.com/docs/\nflows:\n  - name: learning\n    sources: ['/docs/']\n    sinks: ['/docs/course/']\n",
    )
    .unwrap();
    let report = analyze(site.path(), Some(&config));
    assert_eq!(report["pages"], 2);
    assert_eq!(report["links"], 1);
    assert!(report["issues"].as_array().unwrap().is_empty(), "{report}");
}

#[test]
fn subpath_without_trailing_slash_is_a_directory() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("course")).unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='/docs/course/'>Course</a>",
    )
    .unwrap();
    fs::write(site.path().join("course/index.html"), "<h1>Course</h1>").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(&config, "base_url: https://example.com/docs\n").unwrap();
    let report = analyze(site.path(), Some(&config));
    assert_eq!(report["links"], 1);
    assert!(report["issues"].as_array().unwrap().is_empty(), "{report}");
}

#[test]
fn same_page_fragments_do_not_create_self_loops_but_real_self_links_do() {
    let site = tempfile::tempdir().unwrap();
    fs::write(site.path().join("index.html"), "<a href='#one'>Fragment</a><a href='/#two'>Root fragment</a><a href='/index.html#three'>File fragment</a><a href='https://example.com/#four'>Absolute fragment</a>").unwrap();
    let config = site.path().join("config.yaml");
    fs::write(&config, "base_url: https://example.com/\n").unwrap();
    let report = analyze(site.path(), Some(&config));
    assert_eq!(report["links"], 0);
    assert!(report["issues"].as_array().unwrap().is_empty(), "{report}");
    fs::write(site.path().join("index.html"), "<a href='/'>Home</a>").unwrap();
    let report = analyze(site.path(), Some(&config));
    assert!(
        report["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["code"] == "navigation_cycle"),
        "{report}"
    );
}

#[test]
fn base_element_fragment_link_to_another_page_is_preserved() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("course")).unwrap();
    fs::write(
        site.path().join("index.html"),
        "<base href='/course/'><a href='#lesson'>Lesson</a>",
    )
    .unwrap();
    fs::write(site.path().join("course/index.html"), "<h1>Course</h1>").unwrap();
    let report = analyze(site.path(), None);
    assert_eq!(report["links"], 1);
    assert!(report["issues"].as_array().unwrap().is_empty(), "{report}");
}

#[test]
fn meta_refresh_is_not_followed_during_local_analysis() {
    let site = tempfile::tempdir().unwrap();
    fs::create_dir(site.path().join("redirect")).unwrap();
    fs::create_dir(site.path().join("destination")).unwrap();
    fs::write(
        site.path().join("index.html"),
        "<a href='/redirect/'>Continue</a>",
    )
    .unwrap();
    fs::write(
        site.path().join("redirect/index.html"),
        "<meta http-equiv='refresh' content='0; url=/destination/'>",
    )
    .unwrap();
    fs::write(
        site.path().join("destination/index.html"),
        "<h1>Destination</h1>",
    )
    .unwrap();
    let config = site.path().join("config.yaml");
    fs::write(
        &config,
        "flows:\n  - name: purchase\n    sources: ['/']\n    sinks: ['/destination/']\n",
    )
    .unwrap();
    let report = analyze(site.path(), Some(&config));
    assert_eq!(report["links"], 1);
    assert!(
        report["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["code"] == "unreachable_sink"),
        "{report}"
    );
}
