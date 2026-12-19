use anyhow::{Result, bail};
use std::process::Command;

const MAX_DIFF_CHARS: usize = 10_000;

pub struct GitRepo {
    range: Option<String>,
    include_self: bool,
}

impl GitRepo {
    pub fn new(range: Option<String>, include_self: bool) -> Self {
        Self {
            range,
            include_self,
        }
    }

    pub fn preflight(&self) -> Result<()> {
        if self
            .run_git(&["rev-parse", "--is-inside-work-tree"])
            .is_err()
        {
            bail!("Not inside a Git repository.");
        }

        if self.range.is_none()
            && self
                .run_git(&["rev-parse", "--abbrev-ref", "@{u}"])
                .is_err()
        {
            bail!(
                "Current branch has no upstream tracking branch. Set one with 'git branch -u <remote>/<branch>' or pass '--range <duration>'."
            );
        }

        Ok(())
    }

    pub fn has_changes(&self) -> Result<bool> {
        let log = self.incoming_log()?;
        Ok(log != "No matching commits.")
    }

    fn run_git(&self, args: &[&str]) -> Result<String> {
        let output = Command::new("git").args(args).output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("git failed: {}", stderr.trim());
        }

        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    pub fn fetch(&self) -> Result<()> {
        if self.range.is_none() {
            self.run_git(&["fetch", "--quiet"])?;
        }
        Ok(())
    }

    pub fn incoming_log(&self) -> Result<String> {
        let since_arg = self.range.as_ref().map(|r| format!("--since={r}"));
        let mut args = vec!["log"];

        if let Some(ref since) = since_arg {
            args.push(since);
        } else {
            args.push("HEAD..@{u}");
        }

        args.extend(["--pretty=format:%h | %an | %ae | %ar | %s", "--no-merges"]);

        let output = self.run_git(&args)?;

        let my_email = if self.include_self {
            None
        } else {
            self.run_git(&["config", "user.email"])
                .ok()
                .map(|e| e.trim().to_string())
        };

        let filtered: Vec<&str> = output
            .lines()
            .filter(|line| {
                let Some(ref email) = my_email else {
                    return true;
                };
                !line.contains(email)
            })
            .collect();

        if filtered.is_empty() {
            return Ok("No matching commits.".into());
        }

        Ok(filtered.join("\n"))
    }

    pub fn incoming_stat(&self) -> Result<String> {
        let output = self.run_git(&[
            "diff",
            "--stat",
            "--no-color",
            "HEAD..@{u}",
            "--",
            ".",
            ":!Cargo.lock",
            ":!package-lock.json",
        ])?;

        if output.trim().is_empty() {
            Ok("No incoming file changes.".into())
        } else {
            Ok(truncate(output, MAX_DIFF_CHARS))
        }
    }

    pub fn commit_diff(&self, hash: &str) -> Result<String> {
        if hash.is_empty() || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
            bail!("Invalid commit hash: {hash}")
        }

        let output = self.run_git(&[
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

    pub fn file_diff(&self, path: &str) -> Result<String> {
        if path.trim().is_empty() {
            bail!("File path cannot be empty.")
        }

        let output = self.run_git(&[
            "diff",
            "--unified=3",
            "--no-color",
            "HEAD..@{u}",
            "--",
            path,
        ])?;
        if output.trim().is_empty() {
            Ok(format!("No incoming changes for {path}."))
        } else {
            Ok(truncate(output, MAX_DIFF_CHARS))
        }
    }
}

fn truncate(s: String, max_length: usize) -> String {
    match s.char_indices().nth(max_length) {
        Some((idx, _)) => format!("{}\n... [truncated]", &s[..idx]),
        None => s,
    }
}
