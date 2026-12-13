use crate::git::GitRepo;
use crate::ollama::{Message, OllamaClient};
use crate::tools;
use anyhow::Result;
use serde_json::Value;

const MAX_STEPS: usize = 8;
const NUM_CTX: u32 = 16384;

pub struct Agent<'a> {
    client: &'a OllamaClient,
    repo: &'a GitRepo,
    tools: Vec<Value>,
    messages: Vec<Message>,
    verbosity: u8,
}

impl<'a> Agent<'a> {
    pub fn new(client: &'a OllamaClient, repo: &'a GitRepo, verbosity: u8) -> Self {
        let messages = vec![Message {
            role: "system".into(),
            content: "You summarize incoming Git changes from other contributors. Use the available tools to inspect commits and diffs before answering.".into(),
            tool_calls: None,
        }];

        Self {
            client,
            repo,
            tools: tools::definitions(),
            messages,
            verbosity,
        }
    }

    pub async fn ask(&mut self, prompt: &str) -> Result<String> {
        self.messages.push(Message {
            role: "user".into(),
            content: prompt.into(),
            tool_calls: None,
        });
        for step in 1..=MAX_STEPS {
            if self.verbosity >= 1 {
                eprintln!("[step {step}] Calling Ollama...");
            }

            let response = self
                .client
                .chat(&self.messages, &self.tools, NUM_CTX)
                .await?;
            let assistant_msg = response.message;
            self.messages.push(assistant_msg.clone());

            match assistant_msg.tool_calls {
                Some(calls) if !calls.is_empty() => {
                    for call in calls {
                        if self.verbosity >= 1 {
                            eprintln!(
                                "[tool call] {}({})",
                                call.function.name, call.function.arguments
                            );
                        }

                        let output = tools::dispatch(
                            self.repo,
                            &call.function.name,
                            &call.function.arguments,
                        );

                        if self.verbosity >= 2 {
                            eprintln!("[tool response] {}", output)
                        }

                        self.messages.push(Message {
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
}
