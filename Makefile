# Makefile for guessing_game workspace

.DEFAULT_GOAL := help

.PHONY: help
help:
	@echo "Available make commands:"
	@echo "  make check           - Run cargo check for both crates"
	@echo "  make local           - Build the local crate (CLI/GUI)"
	@echo "  make test            - Run tests in the common crate (game logic)"
	@echo ""
	@echo "  make start-gui       - Start the guessing game in GUI (egui) mode"
	@echo "  make start-terminal  - Start the guessing game in terminal mode"
	@echo "  make start-web       - Start the guessing game in the web"


check:
	cargo check -p local
	cargo check -p common
	cargo check -p we

blocal:
	cargo build -p local

test:
	cargo test -p common

start-gui:
	cargo run -p local -- --gui

start-terminal:
	cargo run -p local

web-start:
	(cd web && trunk serve)


