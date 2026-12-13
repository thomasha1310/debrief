# debrief

**debrief** is a command-line tool that summarizes incoming Git changes from other contributors, helping you get caught up on large distributed projects.

## Dependencies

The Rust development toolchain is required for development and compilation. **debrief** uses the Ollama API and a local LLM model to write its summaries. Make sure you have Ollama and a local model installed.

## Usage




```
debrief [-m <model-name>]

OPTIONS
    --model <model-name>, -m <model-name>
        Specifies the Ollama model that debrief uses. The name must match
        the exact identifier from 'ollama list'.
```
