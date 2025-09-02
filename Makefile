.PHONY: fmt lint test build

fmt:
	cargo fmt --all

lint:
	cargo clippy --all-targets -- -D warnings

test:
	cargo test --all

build:
	cargo build --release
