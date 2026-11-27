#!/usr/bin/env bash
set -e

exec bash "$(dirname -- "${BASH_SOURCE[0]}")/examples/run-translator.sh" \
    example_projects.misterqueen_port.agent --model qwen3-coder:30b \
    --model-timeout 600 --planner-max-tokens 1024 "$@"
