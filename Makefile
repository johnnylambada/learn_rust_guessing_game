.DEFAULT_GOAL := help

.PHONY: help
help:
	@echo "Available make commands:"
	@echo "  make check           - Run cargo check for both crates"
	@echo "  make local           - Build the local crate (CLI/GUI)"
	@echo "  make test            - Run tests in the common crate (game logic)"
	@echo ""
	@echo "  make terminal-start  - Start the guessing game in terminal mode"
	@echo "  make gui-start       - Start the guessing game in GUI (egui) mode"
	@echo "  make web-start       - Start the guessing game in the web"

# Makefile for guessing_game workspace

local:
	cargo build -p local

test:
	cargo test -p common

terminal-start:
	cargo run -p local

gui-start:
	cargo run -p local -- --gui

web-start:
	(cd web && trunk serve)

check:
	cargo check -p local
	cargo check -p common
	cargo check -p web
