use anyhow::{Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub function: FunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Serialize)]
pub struct Options {
    pub num_ctx: u32,
}

#[derive(Debug, Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [Message],
    tools: &'a [Value],
    stream: bool,
    options: Options,
}

#[derive(Debug, Deserialize)]
pub struct ChatResponse {
    pub message: Message,
}

pub struct OllamaClient {
    http: Client,
    base_url: String,
    model: String,
}

impl OllamaClient {
    pub fn new(base_url: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            http: Client::new(),
            base_url: base_url.into(),
            model: model.into(),
        }
    }

    pub async fn chat(
        &self,
        messages: &[Message],
        tools: &[Value],
        num_ctx: u32,
    ) -> Result<ChatResponse> {
        let url = format!("{}/api/chat", self.base_url.trim_end_matches('/'));
        let payload = ChatRequest {
            model: &self.model,
            messages,
            tools,
            stream: false,
            options: Options { num_ctx },
        };

        let response = match self.http.post(url).json(&payload).send().await {
            Ok(result) => result,
            Err(err) if err.is_connect() => {
                bail!(
                    "Could not connect to Ollama at {}. Is 'ollama serve' running?",
                    self.base_url
                )
            }
            Err(err) => return Err(err.into()),
        };

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            bail!(
                "Model '{}' not found in Ollama. Run 'ollama pull {}' first, or use a model in 'ollama list'.",
                self.model,
                self.model
            );
        }

        let parsed = response.error_for_status()?.json::<ChatResponse>().await?;

        Ok(parsed)
    }
}
