# CLAUDE.md - APOHARA Framework

## Context

APOHARA is an agentic pipeline orchestration framework written in Rust. It provides:
- Hooks for lifecycle management (session_start, pre_tool, post_tool, notification)
- Agent dispatching with Ralph agent implementation
- Skills loading system
- MCP (Model Context Protocol) server integrations
- Plan parsing and execution

## Key Files

- `src/lib.rs` - Main library exports
- `src/config.rs` - Configuration loading from apohara.toml
- `src/hooks/` - Hook implementations
- `src/agents/` - Agent system (dispatcher, ralph)
- `src/mcp/` - MCP server integrations (browser, filesystem, memory, shell, jira, bright_data)
- `src/plan/` - Plan module with parser and executor
- `apohara.toml` - Framework configuration

## Commands

- `apohara daemon` - Start background daemon
- `apohara run` - Execute a plan or skill
- `apohara shell` - Interactive shell with agent
- `apohara plan` - Execute plan file
- `apohara version` - Show version

## Development

```bash
cargo build
cargo test
cargo run -- version
```

## AGENTE DEFAULT
Por defecto, trabaja como ralph (autonomous execution agent) a menos que el usuario indique otro agente.