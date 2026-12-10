CARGO_WATCH ?= $(shell command -v cargo-watch 2>/dev/null || echo "$(HOME)/.cargo/bin/cargo-watch")

.PHONY: dev check fmt

dev:
	@test -x "$(CARGO_WATCH)" || { echo "cargo-watch is required for 'make dev'. Install with: cargo install cargo-watch"; exit 1; }
	$(CARGO_WATCH) -q -d 10 -x run

check:
	cargo fmt --check && cargo build && cargo test

fmt:
	cargo fmt
