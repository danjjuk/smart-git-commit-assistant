use crate::config::Config;

/// Trait for classifying files by their purpose (test, docs, CI, build).
/// Allows extensibility without modifying core detection logic.
pub trait FileClassifier {
    fn is_test_file(&self, path: &str) -> bool;
    fn is_docs_file(&self, path: &str) -> bool;
    fn is_ci_file(&self, path: &str) -> bool;
    fn is_build_file(&self, path: &str) -> bool;
}

/// Configuration-driven file classifier that consults .sgca.yml patterns.
pub struct ConfigurableFileClassifier<'a> {
    config: Option<&'a Config>,
}

impl<'a> ConfigurableFileClassifier<'a> {
    pub fn new(config: Option<&'a Config>) -> Self {
        Self { config }
    }
}

impl<'a> FileClassifier for ConfigurableFileClassifier<'a> {
    fn is_test_file(&self, path: &str) -> bool {
        // Check config patterns first
        if let Some(cfg) = self.config {
            if let Some(patterns) = &cfg.test_paths {
                for p in patterns {
                    if path.contains(p) {
                        return true;
                    }
                }
            }
        }
        // Fall back to built-in heuristics
        path.contains("test") || 
        path.contains("spec") || 
        path.ends_with("_test.rs") ||
        path.ends_with(".test.rs")
    }

    fn is_docs_file(&self, path: &str) -> bool {
        // Check config patterns first
        if let Some(cfg) = self.config {
            if let Some(patterns) = &cfg.docs_paths {
                for p in patterns {
                    if path.contains(p) {
                        return true;
                    }
                }
            }
        }
        // Fall back to built-in heuristics
        path.ends_with(".md") ||
        path.ends_with(".txt") ||
        path.contains("doc/") ||
        path.contains("README")
    }

    fn is_ci_file(&self, path: &str) -> bool {
        // Check config patterns first
        if let Some(cfg) = self.config {
            if let Some(patterns) = &cfg.ci_paths {
                for p in patterns {
                    if path.contains(p) {
                        return true;
                    }
                }
            }
        }
        // Fall back to built-in heuristics
        path.contains(".github/workflows/") ||
        path.contains(".gitlab-ci") ||
        path.contains("Jenkinsfile") ||
        path.contains(".circleci") ||
        path.contains("travis") ||
        path.contains(".drone") ||
        path.contains("azure-pipelines") ||
        path.ends_with("azure-pipelines.yml") ||
        path.ends_with("azure-pipelines.yaml") ||
        path.contains(".azure-pipelines/")
    }

    fn is_build_file(&self, path: &str) -> bool {
        // Check config patterns first
        if let Some(cfg) = self.config {
            if let Some(patterns) = &cfg.build_paths {
                for p in patterns {
                    if path.contains(p) {
                        return true;
                    }
                }
            }
        }
        // Fall back to built-in heuristics
        path.contains("Cargo.toml") ||
        path.contains("package.json") ||
        path.contains("Makefile") ||
        path.contains("build.gradle") ||
        path.contains("pom.xml") ||
        path.contains("setup.py") ||
        path.ends_with(".lock")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_classifier_test_files() {
        let classifier = ConfigurableFileClassifier::new(None);
        assert!(classifier.is_test_file("src/tests/unit_test.rs"));
        assert!(classifier.is_test_file("test_helper.rs"));
        assert!(!classifier.is_test_file("src/main.rs"));
    }

    #[test]
    fn test_builtin_classifier_docs_files() {
        let classifier = ConfigurableFileClassifier::new(None);
        assert!(classifier.is_docs_file("README.md"));
        assert!(classifier.is_docs_file("doc/usage.txt"));
        assert!(!classifier.is_docs_file("src/main.rs"));
    }

    #[test]
    fn test_builtin_classifier_ci_files() {
        let classifier = ConfigurableFileClassifier::new(None);
        assert!(classifier.is_ci_file(".github/workflows/ci.yml"));
        assert!(classifier.is_ci_file("azure-pipelines.yml"));
        assert!(!classifier.is_ci_file("src/main.rs"));
    }

    #[test]
    fn test_builtin_classifier_build_files() {
        let classifier = ConfigurableFileClassifier::new(None);
        assert!(classifier.is_build_file("Cargo.toml"));
        assert!(classifier.is_build_file("package.json"));
        assert!(!classifier.is_build_file("src/main.rs"));
    }
}
