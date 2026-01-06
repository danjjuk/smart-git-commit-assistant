use clap::Parser;
use sgca::cli::{Cli, Command, GenerateArgs, GenerateMode};

#[test]
fn parse_generate_commit() {
    let args = Cli::parse_from(["sgca", "generate", "commit", "--source", "staged"]);
    match args.command {
        Command::Generate(g) => match g.mode {
            GenerateMode::Commit { source } => assert_eq!(source, "staged".to_string()),
            _ => panic!("Expected Commit mode"),
        },
        _ => panic!("Expected Generate command"),
    }
}

#[test]
fn parse_generate_pr() {
    let args = Cli::parse_from(["sgca", "generate", "pr", "--from-commits", "HEAD~2..HEAD", "--title", "My PR"]);
    match args.command {
        Command::Generate(g) => match g.mode {
            GenerateMode::Pr { from_commits, title } => {
                assert_eq!(from_commits.unwrap(), "HEAD~2..HEAD");
                assert_eq!(title.unwrap(), "My PR");
            }
            _ => panic!("Expected PR mode"),
        },
        _ => panic!("Expected Generate command"),
    }
}
