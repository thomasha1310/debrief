use crate::git::GitRepo;
use crate::ollama::{Message, OllamaClient};
use crate::tools;
use anyhow::Result;

const MAX_STEPS: usize = 8;
const NUM_CTX: u32 = 16384;

pub async fn run(client: &OllamaClient, repo: &GitRepo) -> Result<String> {
    let tool_defs = tools::definitions();
    let mut messages = vec![
        Message {
            role: "system".into(),
            content: "You summarize incoming Git changes from other contributors. Use the available tools to inspect commits and diffs before answering.".into(),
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
                    let output =
                        tools::dispatch(repo, &call.function.name, &call.function.arguments);
                    messages.push(Message {
                        role: "tool".into(),
                        content: output,
                        tool_calls: None,
                    });
                }
            }
            _ => return Ok(assistant_msg.content),
        }
    }

    Ok("Reached max steps without a final answer.".into())
}
