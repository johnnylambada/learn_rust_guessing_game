# Makefile for guessing_game workspace

.DEFAULT_GOAL := help

.PHONY: help
help:
	@echo "Targets:"
	@echo "  check           - Run cargo check for both crates"
	@echo "  local           - Build the local crate (CLI/GUI)"
	@echo "  web             - Build the local crate"
	@echo "  test            - Run tests in the common crate (game logic)"
	@echo ""
	@echo "  start-gui       - Start the guessing game in GUI (egui) mode"
	@echo "  start-terminal  - Start the guessing game in terminal mode"
	@echo "  start-web       - Start the guessing game in the web"
	@echo ""
	@echo "  setup-web       - Set up env for web"


check:
	cargo check -p local
	cargo check -p common
	cargo check -p web

local:
	cargo build -p local

web:
	cargo build -p web

test:
	cargo test -p common

start-gui:
	cargo run -p local -- --gui

start-terminal:
	cargo run -p local

web-start:
	(cd web && trunk serve --open)


web-setup:
	cargo install trunk
	cargo add -p web leptos --features=csr
	rustup target add wasm32-unknown-unknown
