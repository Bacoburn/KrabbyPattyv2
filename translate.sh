#!/usr/bin/env bash
set -e

model=qwen4:35b-a3b
exec bash "$(dirname -- "${BASH_SOURCE[0]}")/examples/run-translator.sh" \
    examples.C_source_files.agent --planner-model "$model" --model "$model" \
    --planner-max-tokens 4096 --max-tokens 2048 "$@"
