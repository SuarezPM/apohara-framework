# APOHARA Framework

Agentic Pipeline Orchestration for High-performance Autonomous Research & Actions

## Overview

APOHARA is a Rust-based framework for orchestrating autonomous agents with hooks, skills, MCP servers, and plan execution capabilities.

## Quick Start

```bash
# Install
chmod +x install.sh && ./install.sh

# Run
apohara version
apohara daemon
apohara run --plan myplan.txt
```

## Structure

- `src/` - Core Rust library
- `src/hooks/` - Lifecycle hooks (session_start, pre_tool, post_tool, notification)
- `src/agents/` - Agent implementations (dispatcher, ralph)
- `src/skills/` - Skill loading system
- `src/mcp/` - MCP server integrations
- `src/plan/` - Plan parsing and execution
- `skills/` - User-defined skills
- `apohara.toml` - Configuration file

## Configuration

Edit `apohara.toml` to configure MCP servers, skills directories, and default agents.