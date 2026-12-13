mod agent;
mod git;
mod ollama;
mod tools;

use anyhow::Result;
use clap::Parser;
use git::GitRepo;
use ollama::OllamaClient;

#[derive(Parser)]
#[command(name = "debrief", about = "Summarize incoming Git changes using a local Ollama model")]
struct Cli {
    #[arg(short, long, default_value = "llama3.2:latest")]
    model: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let repo = GitRepo::new(".");
    repo.fetch()?;

    let client = OllamaClient::new("http://localhost:11434", cli.model);
    let summary = agent::run(&client, &repo).await?;
    println!("{summary}");

    Ok(())
}