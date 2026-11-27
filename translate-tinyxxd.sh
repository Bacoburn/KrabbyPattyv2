#!/usr/bin/env bash
set -e

exec bash "$(dirname -- "${BASH_SOURCE[0]}")/examples/run-translator.sh" \
    example_projects.tinyxxd.agent --model qwen3-coder:30b --model-timeout 900 "$@"
