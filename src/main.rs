mod agent;
mod git;
mod ollama;
mod tools;

use agent::Agent;
use anyhow::Result;
use clap::{ArgAction, Parser};
use git::GitRepo;
use ollama::OllamaClient;
use std::io::{self, BufRead, Write};

#[derive(Parser)]
#[command(
    name = "debrief",
    about = "Summarize incoming Git changes using a local Ollama model"
)]
struct Cli {
    #[arg(short, long, default_value = "llama3.2:latest", help = "Ollama model to use; must be installed with 'ollama pull <MODEL>'")]
    model: String,

    #[arg(short, long, value_parser = parse_range, help = "Summarize (local) commits within a time range (e.g. 30m, 24h, 7d)")]
    range: Option<String>,

    #[arg(long, help = "Include your own commits in the summary")]
    include_self: bool,

    #[arg(short, long, action = ArgAction::Count)]
    verbose: u8,

    #[arg(long, help = "Print the initial summary and exit without prompting for follow-ups")]
    no_interactive: bool,
}

fn parse_range(input: &str) -> Result<String, String> {
    if input.len() < 2 {
        return Err("Expected format like 30m, 24h, or 7d".into());
    }

    let (num_str, unit) = input.split_at(input.len() - 1);
    let value: u64 = num_str
        .parse()
        .map_err(|_| format!("Invalid number in range: {input}"))?;

    if value == 0 {
        return Err("Range must be greater than 0".into());
    }

    let unit_word = match unit {
        "m" => "minutes",
        "h" => "hours",
        "d" => "days",
        _ => return Err(format!("Unsupported unit '{unit}'. Use m, h, or d.")),
    };

    Ok(format!("{value} {unit_word} ago"))
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let repo = GitRepo::new(cli.range, cli.include_self);
    repo.preflight()?;
    repo.fetch()?;

    if !repo.has_changes()? {
        println!("Already up to date.");
        return Ok(());
    }

    let client = OllamaClient::new("http://localhost:11434", cli.model);
    let mut agent = Agent::new(&client, &repo, cli.verbose);

    let summary = agent
        .ask("What incoming changes were recently made by others? Lead with a brief high-level summary grouped by impact/area rather than listing every commit verbatim. Use tools such as `git_incoming_log` and `git_commit_diff` selectively when commit messages are vague. Keep interactive follow-up answers concise and grounded in actual diffs.")
        .await?;
    println!("{summary}");

    if !cli.no_interactive {
        let stdin = io::stdin();
        let mut stdout = io::stdout();

        loop {
            print!("\n> ");
            stdout.flush()?;

            let mut input = String::new();
            if stdin.lock().read_line(&mut input)? == 0 {
                break;
            }

            let trimmed = input.trim();
            if trimmed.is_empty() {
                continue;
            }
            if matches!(trimmed, "exit" | "quit" | "/q" | "/bye" | "q") {
                break;
            }

            let reply = agent.ask(trimmed).await?;
            println!("\n{reply}");
        }
    }

    Ok(())
}
