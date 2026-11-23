#!/usr/bin/env bash
set -e

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
exec python3 -m examples.bugfixes.agent \
    --planner-model 'hf.co/ornith-ai/Ornith-1.5-9B-GGUF:Q5_K_M' \
    --planner-reasoning-effort none --planner-max-tokens 512 \
    --model qwen3.8:27b --reasoning-effort none --max-tokens 2048 \
    --model-timeout 300 --output-dir examples/bugfixes/generated-ornith-qwen38 \
    "$@"
