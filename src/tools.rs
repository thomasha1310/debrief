use anyhow::{Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::process::Command;

fn run_git(args: &[&str]) -> Result<String> {
    let output = Command::new("git").args(args).output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("git failed: {}", stderr.trim());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn definitions() -> Vec<Value> {
    vec![
        json!({
            "type": "function",
            "function": {
                "name": "git_incoming_log",
                "description": "Lists incoming commits from the remote tracking branch. If there are no incoming commits, then the output is empty.",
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
    ]
}

#[derive(Deserialize)]
struct CommitDiffArgs {
    hash: String,
}

pub fn dispatch(name: &str, args: &Value) -> String {
    let result = match name {
        "git_incoming_log" => git_incoming_log(),
        "git_commit_diff" => match serde_json::from_value::<CommitDiffArgs>(args.clone()) {
            Ok(parsed) => git_commit_diff(&parsed.hash),
            Err(e) => return format!("Invalid arguments: {e}"),
        },
        _ => return format!("Unknown tool: {name}"),
    };

    match result {
        Ok(output) => output,
        Err(e) => format!("Tool error: {e}"),
    }
}

fn git_incoming_log() -> Result<String> {
    run_git(&["fetch", "--quiet"])?;
    run_git(&[
        "log",
        "HEAD..@{u}",
        "--pretty=format:%h | %an | %ar | %s",
        "--no-merges",
    ])
}

const MAX_DIFF_CHARS: usize = 10_000;

fn git_commit_diff(hash: &str) -> Result<String> {
    let output = run_git(&[
        "show",
        hash,
        "--stat",
        "--patch",
        "--unified=3",
        "--no-color",
        "--",
        ".",
        ":!Cargo.lock",
        ":!package-lock.json",
    ])?;

    Ok(truncate(output, MAX_DIFF_CHARS))
}

fn truncate(s: String, max_chars: usize) -> String {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => format!("{}\n... [truncated]", &s[..idx]),
        None => s,
    }
}
