# debrief

**debrief** (`git debrief`) is a command-line tool that summarizes incoming Git changes from other contributors, helping you get caught up on active projects without manually digging through commits.

## Dependencies

The Rust development toolchain is required for building and installing. Git is required. **debrief** uses the Ollama API and a local LLM model to write its summaries. Make sure you have Ollama and a local model installed.

## Installation

Clone the repository and install the `git-debrief` binary using Cargo:
```bash
git clone https://github.com/thomasha1310/debrief
cd debrief
cargo install --path .
```

Ensure `~/.cargo/bin` is on your `$PATH`. Git automatically recognizes `git-debrief` as the `git debrief` subcommand.

## Usage

Run `git debrief` from inside any Git repository:

```
git debrief [OPTIONS]

Options:
  -m, --model <MODEL>   Ollama model to use; must be installed with 'ollama pull <MODEL>' [default: llama3.2:latest]
  -r, --range <RANGE>   Summarize (local) commits within a time range (e.g. 30m, 24h, 7d)
      --include-self    Include your own commits in the summary
  -v, --verbose...      
      --no-interactive  Print the initial summary and exit without prompting for follow-ups
  -h, --help            Print help
```

For instance, running `git pull` followed by `git debrief`:
```
> git debrief
Already up to date.
```
