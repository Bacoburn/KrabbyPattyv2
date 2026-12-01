#!/usr/bin/env bash
set -e

exec bash "$(dirname -- "${BASH_SOURCE[0]}")/examples/run-translator.sh" \
    examples.C_source_files.agent --model qwen3-coder:30b \
    --planner-max-tokens 4096 --max-tokens 2048 "$@"
