#!/usr/bin/env bash
set -e

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
exec python3 -m examples.C_source_files.agent \
    --planner-model qwen3.6:35b-a3b \
    --planner-reasoning-effort none --planner-max-tokens 512 \
    --model qwen3.8:27b --reasoning-effort none --max-tokens 2048 \
    --model-timeout 300 \
    "$@"
