# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

`how-to-do-it` is a Rust CLI tool that translates natural language descriptions into accurate shell commands using AI (OpenAI API compatible).

## Build & Run Commands

```bash
cargo build --release   # Build optimized binary
cargo run -- "query"     # Run with a query (quick mode)
cargo run                # Run in REPL mode (no args)
cargo test               # Run all tests (inline in src/*.rs)
cargo test ai::tests     # Run specific test module
cargo run -- clear-cache # Clear the cache
cargo run -- history     # Show query history
```

## Architecture

```
src/
├── main.rs      # CLI entry using clap, routes to quick/repl mode
├── ai.rs        # OpenAI API client, prompt building, response parsing
├── cache.rs     # SQLite cache (query_hash → command), TTL-based expiration
├── config.rs    # TOML config loader, creates default config on first run
├── history.rs   # SQLite history (query + chosen_command + mode + timestamp)
├── models.rs    # Data structures: CommandCandidate, AiResponse, CacheEntry, HistoryEntry
├── quick.rs     # Single-query mode: check cache → query AI → select → exit
└── repl.rs      # Interactive mode: loop, cache hit, query AI, select, continue
```

## Key Design Notes

- **Cache key**: SHA256 hash of the query text (not the natural language input)
- **Cache storage**: `~/.local/share/how/cache.db` (SQLite, shared with history)
- **Config location**: `~/.config/how/config.toml` (auto-created with defaults if missing)
- **Two execution modes**: `quick` (one query then exit) and `repl` (interactive loop)
- **AI prompt**: System prompt instructs AI to return exactly 3 JSON candidates with index, command, and explanation
- **Cache TTL**: 720 hours (30 days) default, configurable in config.toml
