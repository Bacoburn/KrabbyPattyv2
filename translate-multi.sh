#!/usr/bin/env bash
set -e

exec bash "$(dirname -- "${BASH_SOURCE[0]}")/examples/run-translator.sh" \
    examples.multi_thread.agent --max-tokens 16384 "$@"
