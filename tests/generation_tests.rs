use sgca::{generator, diff_parser::FileDiff, config::Config};

#[test]
fn render_template_replaces_placeholders() {
    let tmpl = "Hello, {{name}}!";
    let mut ctx = std::collections::HashMap::new();
    ctx.insert("name", "Dan".to_string());

    let out = generator::render_template(tmpl, &ctx);
    assert_eq!(out, "Hello, Dan!");
}

#[test]
fn generate_commit_from_parsed_diff_uses_heuristics() {
    let file = FileDiff {
        file_path: "src/lib.rs".into(),
        additions: vec!["add new api for widgets".into()],
        deletions: vec![],
    };

    let parsed = sgca::diff_parser::ParsedDiff::new(vec![file]);
    let cfg = Config::default();

    let out = generator::generate_commit(&parsed, &cfg);
    assert!(out.contains("add new functionality") || out.contains("add new"));
}

#[test]
fn generate_changelog_groups_items() {
    let commits = vec![
        ("add new widget".into(), "feat".into(), "abc123".into()),
        ("fix crash on start".into(), "fix".into(), "def456".into()),
    ];

    let cfg = Config::default();
    let out = generator::generate_changelog(&commits, &cfg);

    assert!(out.contains("## Unreleased"));
    assert!(out.contains("### feat"));
    assert!(out.contains("- add new widget (abc123)"));
}
