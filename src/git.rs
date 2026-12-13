use anyhow::{Result, bail};
use std::path::PathBuf;
use std::process::Command;

const MAX_DIFF_CHARS: usize = 10_000;

pub struct GitRepo {
    pub path: PathBuf,
}

impl GitRepo {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    fn run_git(&self, args: &[&str]) -> Result<String> {
        let output = Command::new("git")
            .current_dir(&self.path)
            .args(args)
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("git failed: {}", stderr.trim());
        }

        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    pub fn fetch(&self) -> Result<()> {
        self.run_git(&["fetch", "--quiet"])?;
        Ok(())
    }

    pub fn incoming_log(&self) -> Result<String> {
        self.run_git(&["fetch", "--quiet"])?;
        let output = self.run_git(&[
            "log",
            "HEAD..@{u}",
            "--pretty=format:%h | %an | %ar | %s",
            "--no-merges",
        ])?;

        if output.trim().is_empty() {
            Ok("No incoming commits.".into())
        } else {
            Ok(output)
        }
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
