"""Generate model instructions and reuse them while the planner inputs match."""

from hashlib import sha256
import json
from pathlib import Path
import tempfile

from translator import request_completion


def translation_plan(args, path, *, prompt, context, announce):
    messages = [{"role": "system", "content": prompt}, {"role": "user", "content": context}]
    settings = {
        "model": args.planner_model,
        "reasoning_effort": args.planner_reasoning_effort,
        "max_tokens": args.planner_max_tokens,
    }
    digest = sha256(json.dumps([messages, settings], sort_keys=True).encode()).hexdigest()
    header = f"<!-- Planner inputs SHA-256 {digest} -->\n\n"
    if path.is_file():
        cached = path.read_text(encoding="utf-8")
        if cached.startswith(header) and cached[len(header):].strip():
            return cached[len(header):].removesuffix("\n")

    announce()
    plan = request_completion(args, messages, **settings)
    with tempfile.TemporaryDirectory(prefix=".plan-", dir=path.parent) as directory:
        pending = Path(directory) / path.name
        pending.write_text(header + plan + "\n", encoding="utf-8")
        pending.replace(path)
    return plan
