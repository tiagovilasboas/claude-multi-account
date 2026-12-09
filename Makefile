.PHONY: check fmt lint test hooks build

check: fmt lint test ## the gate: same as CI and the pre-push hook

fmt:
	cargo fmt --all -- --check

lint:
	cargo clippy --all-targets -- -D warnings

test:
	cargo test --all-targets

build:
	cargo build --release

hooks: ## install the git hooks (needs lefthook on PATH)
	lefthook install
