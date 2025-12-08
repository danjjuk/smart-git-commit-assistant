// Test suite for commit type detection

#[cfg(test)]
mod tests {
    use sgca::diff_parser::FileDiff;

    /// Helper to create a FileDiff for testing
    fn create_file_diff(
        path: &str,
        additions: Vec<&str>,
        deletions: Vec<&str>,
    ) -> FileDiff {
        FileDiff {
            file_path: path.to_string(),
            additions: additions.iter().map(|s| s.to_string()).collect(),
            deletions: deletions.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn test_fix_detection() {
        let files = vec![
            create_file_diff(
                "src/parser.rs",
                vec![
                    "if config.is_invalid() {",
                    "    crash_handler();",
                    "    return None;",
                    "}",
                ],
                vec!["parse_without_validation();"],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("fix:"), "Should detect fix commit with bug/crash keywords, got: {}", summary);
    }

    #[test]
    fn test_docs_detection() {
        let files = vec![
            create_file_diff("README.md", vec!["# Updated Documentation"], vec![]),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("docs:"), "Should detect docs commit");
    }

    #[test]
    fn test_test_detection() {
        let files = vec![
            create_file_diff(
                "src/tests/unit_test.rs",
                vec!["#[test]", "fn test_parse() {", "    assert!(true);", "}"],
                vec![],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("test:"), "Should detect test commit");
    }

    #[test]
    fn test_ci_detection_github() {
        let files = vec![
            create_file_diff(
                ".github/workflows/test.yml",
                vec!["name: Run Tests", "on: [push]"],
                vec![],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        println!("GitHub Actions summary: {}", summary);
        assert!(summary.starts_with("ci:"), "Should detect GitHub Actions CI commit");
    }

    #[test]
    fn test_ci_detection_gitlab() {
        let files = vec![
            create_file_diff(
                ".gitlab-ci.yml",
                vec!["stages:", "  - test"],
                vec![],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("ci:"), "Should detect GitLab CI commit");
    }

    #[test]
    fn test_ci_detection_azure() {
        let files = vec![
            create_file_diff(
                "azure-pipelines.yml",
                vec!["trigger:", "  - main"],
                vec![],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("ci:"), "Should detect Azure DevOps CI commit");
    }

    #[test]
    fn test_ci_detection_jenkins() {
        let files = vec![
            create_file_diff(
                "Jenkinsfile",
                vec!["pipeline {", "  agent any", "}"],
                vec![],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("ci:"), "Should detect Jenkins CI commit");
    }

    #[test]
    fn test_build_detection() {
        let files = vec![
            create_file_diff(
                "Cargo.toml",
                vec!["[dependencies]", "tokio = { version = \"1.0\" }"],
                vec![],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("build:"), "Should detect build commit");
    }

    #[test]
    fn test_perf_detection() {
        let files = vec![
            create_file_diff(
                "src/algorithm.rs",
                vec!["fn optimized_loop() {", "    for x in 0..1000 { process(x); }", "}"],
                vec!["fn old_loop() { }"],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("perf:"), "Should detect performance commit, got: {}", summary);
    }

    #[test]
    fn test_refactor_detection() {
        let files = vec![
            create_file_diff(
                "src/main.rs",
                vec!["fn new_helper() { }"],
                vec![
                    "fn old_code() { }",
                    "fn old_helper() { }",
                    "fn legacy_function() { }",
                ],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("refactor:"), "Should detect refactor commit (deletions > additions)");
    }

    #[test]
    fn test_feat_detection() {
        let files = vec![
            create_file_diff(
                "src/new_feature.rs",
                vec!["pub fn new_feature() {", "    println!(\"New feature!\");", "}"],
                vec![],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("feat:"), "Should detect feat commit (additions > deletions)");
    }

    #[test]
    fn test_chore_detection() {
        let files = vec![
            create_file_diff(
                "src/main.rs",
                vec!["// Updated comment"],
                vec!["// Old comment"],
            ),
        ];
        
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert!(summary.starts_with("chore:"), "Should detect chore commit (equal additions/deletions)");
    }

    #[test]
    fn test_empty_diff() {
        let files = vec![];
        let summary = sgca::diff_parser::summarize_diff(&files, None);
        assert_eq!(summary, "chore: update", "Should return default chore message for empty diff");
    }
}
