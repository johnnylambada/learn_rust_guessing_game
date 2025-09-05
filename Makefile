.DEFAULT_GOAL := help

.PHONY: help
help:
	@echo "Available make commands:"
	@echo "  make check           - Run cargo check for both crates"
	@echo "  make gui-start       - Start the guessing game in GUI (egui) mode"
	@echo "  make local           - Build the local crate (CLI/GUI)"
	@echo "  make terminal-start  - Start the guessing game in terminal mode"
	@echo "  make test            - Run tests in the common crate (game logic)"

# Makefile for guessing_game workspace

local:
	cargo build -p local

test:
	cargo test -p common

terminal-start:
	cargo run -p local

gui-start:
	cargo run -p local -- --gui

check:
	cargo check -p local
	cargo check -p common
