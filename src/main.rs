mod ollama;
mod tools;

use anyhow::Result;
use clap::Parser;
use ollama::{Message, OllamaClient};

const MAX_STEPS: usize = 8;
const NUM_CTX: u32 = 16384;

#[derive(Parser)]
#[command(name = "debrief", about = "Summarize incoming Git changes using a local Ollama model")]
struct Cli {
    #[arg(short, long, default_value = "llama3.2:latest")]
    model: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    eprintln!("Using model {}...", cli.model);
    let client = OllamaClient::new("http://localhost:11434", cli.model);
    let tool_defs = tools::definitions();

    let mut messages = vec![
        Message {
            role: "system".into(),
            content: "You summarize incoming Git changes from other contributors. Use the available tools to inspect commits before answering.".into(),
            tool_calls: None,
        },
        Message {
            role: "user".into(),
            content: "What incoming changes were recently made by others?".into(),
            tool_calls: None,
        },
    ];

    for step in 1..=MAX_STEPS {
        eprintln!("[step {step}] Calling Ollama...");
        let response = client.chat(&messages, &tool_defs, NUM_CTX).await?;
        let assistant_msg = response.message;
        messages.push(assistant_msg.clone());

        match assistant_msg.tool_calls {
            Some(calls) if !calls.is_empty() => {
                for call in calls {
                    eprintln!(
                        "[tool call] {}({})",
                        call.function.name, call.function.arguments
                    );
                    let output = tools::dispatch(&call.function.name, &call.function.arguments);
                    eprintln!("[tool output]\n{output}");
                    messages.push(Message {
                        role: "tool".into(),
                        content: output,
                        tool_calls: None,
                    });
                }
            }
            _ => {
                println!("{}", assistant_msg.content);
                return Ok(());
            }
        }
    }

    println!("Reached max steps without a final answer.");
    Ok(())
}