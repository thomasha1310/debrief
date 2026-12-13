use crate::git::GitRepo;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct CommitDiffArgs {
    hash: String,
}

#[derive(Deserialize)]
struct FileDiffArgs {
    path: String,
}

pub fn definitions() -> Vec<Value> {
    vec![
        json!({
            "type": "function",
            "function": {
                "name": "git_incoming_log",
                "description": "Lists incoming commits from the remote tracking branch.",
                "parameters": {
                    "type": "object",
                    "properties": {},
                    "required": []
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "git_commit_diff",
                "description": "Shows the summary and diff for a specific commit hash.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "hash": {
                            "type": "string",
                            "description": "The commit hash from git_incoming_log."
                        }
                    },
                    "required": ["hash"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "git_incoming_stat",
                "description": "Shows a file-level summary of all incoming changes from the remote tracking branch.",
                "parameters": {
                    "type": "object",
                    "properties": {},
                    "required": []
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "git_file_diff",
                "description": "Shows the combined incoming diff for a single file path.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {
                            "type": "string",
                            "description": "Relative file path from git_incoming_stat."
                        }
                    },
                    "required": ["path"]
                }
            }
        }),
    ]
}

pub fn dispatch(repo: &GitRepo, name: &str, args: &Value) -> String {
    let result = match name {
        "git_incoming_log" => repo.incoming_log(),
        "git_incoming_stat" => repo.incoming_stat(),
        "git_commit_diff" => match serde_json::from_value::<CommitDiffArgs>(args.clone()) {
            Ok(parsed) => repo.commit_diff(&parsed.hash),
            Err(e) => return format!("Invalid arguments: {e}"),
        },
        "git_file_diff" => match serde_json::from_value::<FileDiffArgs>(args.clone()) {
            Ok(parsed) => repo.file_diff(&parsed.path),
            Err(e) => return format!("Invalid arguments: {e}"),
        },
        _ => return format!("Unknown tool: {name}"),
    };

    match result {
        Ok(output) => output,
        Err(e) => format!("Tool error: {e}"),
    }
}
