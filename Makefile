# Canonical entry points. `scripts/check_and_verify.sh` is the real gate; these targets exist so the
# command is discoverable (Hermes reads `test`/`check` targets as a project's verify commands) instead
# of being remembered from prose.
.PHONY: test check claims

test:
	python3 -B -m unittest discover

check:
	sh scripts/check_and_verify.sh

claims:
	python3 -B scripts/check_context_claims.py
