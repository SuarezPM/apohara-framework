# MCPS.md — Guía de MCPs Configurados

## Overview

APOHARA configura 8 MCP servers para capacidades extendidas:

```
brave-search    → Búsqueda web rápida
tavily          → Búsqueda avanzada con AI
filesystem      → Acceso a filesystem con permisos
memory          → Persistencia de memoria entre sesiones
github          → Integración GitHub (PRs, issues, CI)
shell-exec      → Ejecución de comandos privilegiados
jira            → Gestión de issues Jira Cloud
bright-data     → Web scraping con unlocker
```

## Configuración

```json
{
  "mcpServers": {
    "brave-search": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-brave-search"],
      "env": {
        "BRAVE_API_KEY": "${BRAVE_API_KEY}"
      }
    },
    "tavily": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-tavily"],
      "env": {
        "TAVILY_API_KEY": "${TAVILY_API_KEY}"
      }
    },
    "filesystem": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-filesystem"],
      "args": ["/home/thelinconx"]
    },
    "memory": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-memory"]
    },
    "github": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-github"],
      "env": {
        "GITHUB_TOKEN": "${GITHUB_TOKEN}"
      }
    },
    "shell-exec": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-shell"],
      "env": {
        "ALLOWED_COMMANDS": "git,npm,cargo,rustc,curl"
      }
    },
    "jira": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-jira"],
      "env": {
        "JIRA_URL": "${JIRA_URL}",
        "JIRA_TOKEN": "${JIRA_TOKEN}",
        "JIRA_EMAIL": "${JIRA_EMAIL}"
      }
    },
    "bright-data": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-bright-data"],
      "env": {
        "BRIGHT_DATA_KEY": "${BRIGHT_DATA_KEY}"
      }
    }
  }
}
```

## Detalle de MCPs

### brave-search

**Capacidad:** Búsqueda web rápida con Brave Search API.

**Uso:**
```bash
# Desde código
mcp__brave-search__search({ query: "Rust async runtime" })
```

**Configuración:** Requiere `BRAVE_API_KEY` en environment.

---

### tavily

**Capacidad:** Búsqueda con AI summarization, mejor para investigación profunda.

**Uso:**
```bash
mcp__tavily__search({ query: "APOHARA framework architecture", search_depth: "advanced" })
```

**Configuración:** Requiere `TAVILY_API_KEY`.

---

### filesystem

**Capacidad:** Lectura/escritura de archivos con acceso controlado.

**Uso:**
```bash
mcp__filesystem__read_file({ path: "/home/thelinconx/project/src/main.rs" })
mcp__filesystem__write_file({ path: "/home/thelinconx/project/test.txt", content: "hello" })
```

**Permisos:** Solo acceso a `/home/thelinconx` y subdirectorios.

---

### memory

**Capacidad:** Persistencia de información entre sesiones.

**Uso:**
```bash
mcp__memory__remember({ key: "user-preferences", value: { theme: "dark" } })
mcp__memory__recall({ key: "user-preferences" })
```

**Storage:** SQLite local en `.apohara/memory.db`.

---

### github

**Capacidad:** PRs, issues, commits, CI status.

**Uso:**
```bash
mcp__github__create_pr({ title: "Add feature X", body: "...", head: "feature-x", base: "main" })
mcp__github__list_issues({ repo: "owner/repo", state: "open" })
mcp__github__get_commit_status({ sha: "abc123" })
```

**Scopes:** `repo`, `workflow` (para CI).

---

### shell-exec

**Capacidad:** Ejecución de comandos shell con salida estructurada.

**Uso:**
```bash
mcp__shell-exec__execute({ command: "cargo build 2>&1", timeout: 300 })
```

**Seguridad:** Lista blanca de comandos permitidos.

---

### jira

**Capacidad:** Gestión de issues, transiciones, comments.

**Uso:**
```bash
mcp__jira__create_issue({ project: "APO", type: "task", title: "Implementar X" })
mcp__jira__transition_issue({ issue: "APO-123", to: "Done" })
```

**Auth:** Token + Email para Jira Cloud.

---

### bright-data

**Capacidad:** Web scraping绕过 blockers y geo-restrictions.

**Uso:**
```bash
mcp__bright-data__scrape({ url: "https://example.com", extraction: "html" })
```

**Nota:** Requiere cuenta de Bright Data con zonas activas.

## Variables de Entorno Requeridas

```bash
# Búsqueda
BRAVE_API_KEY=your_brave_key
TAVILY_API_KEY=your_tavily_key

# GitHub
GITHUB_TOKEN=ghp_your_token

# Jira
JIRA_URL=https://your-domain.atlassian.net
JIRA_EMAIL=your@email.com
JIRA_TOKEN=your_api_token

# Bright Data
BRIGHT_DATA_KEY=your_zone_key
```

## Troubleshooting

**MCP no conecta:**
→ Verificar que npx funciona: `npx -y`
→ Revisar API key en environment
→ Ver logs: `.apohara/mcp-logs/`

**brave-search fails:**
→ Verificar BRAVE_API_KEY válido
→ Rate limit: esperar 1 min entre requests

**github auth error:**
→ Verificar GITHUB_TOKEN con `gh auth status`
→ Scopes: necesita `repo` para PRs