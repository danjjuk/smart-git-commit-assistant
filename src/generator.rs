use crate::config::Config;
use crate::diff_parser::ParsedDiff;
use std::collections::HashMap;

/// Render a very small template language: replace {{var}} with context[var].
/// This is intentionally minimal; we can swap in a template crate (handlebars/tera)
/// later when we need loops/conditionals.
pub fn render_template(template: &str, context: &HashMap<&str, String>) -> String {
    let re = regex::Regex::new(r"\{\{\s*([a-zA-Z0-9_]+)\s*\}\}").unwrap();
    re.replace_all(template, |caps: &regex::Captures| {
        // Extract the capture as a &str so the HashMap key type is clear to the compiler
        let key = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        context.get(key).cloned().unwrap_or_default()
    })
    .into_owned()
}

/// Generate a basic commit message from a parsed diff and config/templates.
pub fn generate_commit(parsed: &ParsedDiff, cfg: &Config) -> String {
    let summary_text = parsed.summarize_changes();

    // Simple heuristic for summary (placeholder for ML model-based summary)
    let summary = if summary_text.contains("error") || summary_text.contains("panic") {
        "fix error handling".to_string()
    } else if summary_text.contains("add") || summary_text.contains("+") {
        "add new functionality".to_string()
    } else if summary_text.contains("remove") || summary_text.contains("-") {
        "remove unused code".to_string()
    } else {
        "update code".to_string()
    };

    let commit_tmpl = cfg
        .commit_template
        .as_deref()
        .unwrap_or("{{type}}: {{summary}}\n\n{{body}}\n\n{{footer}}");

    let mut ctx: HashMap<&str, String> = HashMap::new();
    let ty = cfg.default_type.clone().unwrap_or_else(|| "chore".into());
    let scope = cfg.default_scope.clone().unwrap_or_default();

    ctx.insert("type", ty);
    ctx.insert("scope", scope.clone());
    ctx.insert("breaking", "".into());
    ctx.insert("summary", summary.clone());
    ctx.insert("body", summary_text);
    ctx.insert("footer", "".into());

    // Render template and return
    let mut out = render_template(commit_tmpl, &ctx);

    // If the template didn't include the scope in an expected way, attempt to add it
    if out.contains("{{scope}}") { out = out.replace("{{scope}}", &scope); }

    out
}

/// Generate a simple PR description from a title and a list of changed files/summary.
pub fn generate_pr(title: &str, changes: &str, cfg: &Config) -> String {
    let pr_tmpl = cfg
        .pr_template
        .as_deref()
        .unwrap_or("# {{title}}\n\n## Summary\n{{summary}}\n\n## Changes\n{{changes}}\n");

    let mut ctx: HashMap<&str, String> = HashMap::new();
    ctx.insert("title", title.to_string());
    ctx.insert("summary", title.to_string());
    ctx.insert("changes", changes.to_string());
    ctx.insert("testing", "".into());
    ctx.insert("issues", "".into());

    render_template(pr_tmpl, &ctx)
}

/// Generate a changelog "Unreleased" section grouping commits by type.
/// `commits` is a slice of tuples: (summary, commit_type, short_sha)
pub fn generate_changelog(commits: &[(String, String, String)], cfg: &Config) -> String {
    let grouping = cfg
        .changelog_grouping
        .clone()
        .unwrap_or_else(|| vec!["feat".into(), "fix".into(), "chore".into()]);

    let mut groups: HashMap<String, Vec<String>> = HashMap::new();
    for (summary, ctype, sha) in commits.iter() {
        groups
            .entry(ctype.clone())
            .or_default()
            .push(format!("- {} ({})", summary, sha));
    }

    let mut out = String::new();
    let title = cfg
        .changelog_unreleased_title
        .clone()
        .unwrap_or_else(|| "Unreleased".into());
    out.push_str(&format!("## {}\n\n", title));

    for grp in grouping.iter() {
        if let Some(items) = groups.get(grp) {
            out.push_str(&format!("### {}\n\n", grp));
            for item in items { out.push_str(&format!("{}\n", item)); }
            out.push_str("\n");
        }
    }

    // Add any other groups that weren't in the configured ordering
    for (k, items) in groups.iter() {
        if grouping.contains(k) { continue; }
        out.push_str(&format!("### {}\n\n", k));
        for item in items { out.push_str(&format!("{}\n", item)); }
        out.push_str("\n");
    }

    out
}
