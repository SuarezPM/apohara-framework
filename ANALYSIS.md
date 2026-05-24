# APOHARA FRAMEWORK — Análisis Técnico Completo y Mega-Prompt de Construcción

> **Fecha:** 24 Mayo 2026 | **Stack recomendado:** Rust + TOML + Shell + Markdown

---

## 1. Análisis Detallado de los 4 Repos

### 1.1 `obra/superpowers` — El Metodológico Puro

**Estructura detectada:**
- 16 skills (incluyendo `using-superpowers` como bootstrap)
- 4 agentes internos (code-reviewer, implementer, spec-reviewer, code-quality-reviewer)
- Hooks de SessionStart para inyección de contexto
- Soporte multi-harness: Claude Code, Codex CLI, Codex App, Factory Droid, Gemini CLI, OpenCode, Cursor, GitHub Copilot CLI
- 0 MCPs, 0 agentes externos nombrados

**ADN único:** Flujo `brainstorming → writing-plans → subagent-driven-development` con HARD-GATE (no implementar hasta que el diseño sea aprobado). TDD para skills (RED-GREEN-REFACTOR en documentación). Iron Law patterns. Two-stage review post-implementación.

**Métricas:**
- Skills: 16
- Agentes nombrados: 4 (implícito en skills)
- Hooks: 2 (SessionStart + experimental.chat.messages.transform)
- Commands: 0
- MCPs: 0
- Total files: 176
- README: 8,354 bytes

**PUNTOS FUERTES:**
- Skill auto-trigger system (el agente decide qué skill cargar por contexto)
- Git worktrees para aislamiento de desarrollo
- Zero-dependency plugin design (política explícita anti-third-party-deps)
- TDD aplicado a la escritura de skills (no puedes escribir una skill sin un test que falle primero)
- 8 harnesses soportados (el más portable de los 4)
- Provenance-based cleanup para worktrees (solo limpia lo que el propio plugin creó)
- Two-stage review: spec compliance primero, code quality después

**PUNTOS DÉBILES:**
- 0 MCPs — no tiene integración con herramientas externas
- Sin agentes especializados externos (todo está embebido en skills)
- TDD estricto choca con el flujo de vibecoding iterativo/experimental
- Sin capacidades sudo/root/sistema
- Sin búsqueda en internet
- Sin modo AFK/autónomo real
- Hooks de sesión son básicos (shell scripts)

---

### 1.2 `yeachan-heo/oh-my-claudecode` — El Más Rico en Conceptos

**Estructura detectada:**
- 39 skills organizadas en workflow skills, system skills, meta skills
- 19 agentes especializados con selección de modelo (haiku/sonnet/opus)
- 18 hooks cubriendo todo el lifecycle: UserPromptSubmit, SessionStart, PreToolUse, PostToolUse, SubagentStart/Stop, PreCompact, Stop, SessionEnd
- Sistema de missions con sandbox
- Bridge para integración multi-harness
- Shellmark para bookmarks de shell
- 1 MCP server (OMC MCP Server vía bridge)
- Stack: TypeScript + Node.js + esbuild + Vitest

**ADN único:** RALPH mode (persistencia hasta completar), RALPLAN-DR (consenso entre Planner/Architect/Critic), Ouroboros-inspired ambiguity gating, tri-model synthesis (Claude+Codex+Gemini), evolutionary self-improve con tournament selection, LLM Wiki con wiki-link syntax.

**Métricas:**
- Skills: 39
- Agentes nombrados: 19
- Hooks: 18
- Commands: 26
- MCPs: 1 (OMC MCP Server)
- Missions: 4
- Total files: 5,596
- README: 32,629 bytes
- AGENTS.md: muy pesado (~20KB)

**PUNTOS FUERTES:**
- El más completo en conceptos de agentes (19 agentes especializados)
- RALPH mode = modo AFK real (persiste hasta completar todas las user stories)
- Sistema de missions de alto nivel
- Multi-provider orchestration (Claude Code teams + tmux CLI workers + tri-model)
- Parallel scientist research (sciomc skill)
- Skill extraction/capture (skillify) para aprender de sesiones
- LLM Wiki persistente entre sesiones
- HUD statusline para feedback visual
- Notification integrations (Telegram, Discord, Slack)
- CLAUDE.md de 116 líneas vs superpowers' ~20 líneas

**PUNTOS DÉBILES:**
- Ruby dependency para Ralph mode (añade runtime requirement)
- tmux es obligatorio para features clave (team CLI workers, rate-limit wait)
- Complejidad abrumadora — 39 skills + 19 agentes + 18 hooks = curva de aprendizaje alta
- Mission system poco documentado
- State persistence via JSON files en .omc/ (potential de corrupción en acceso concurrente)
- NPM dependency overhead (3.3MB bridge/cli.cjs, 980KB mcp-server.cjs)
- Sin capacidades sudo/root/sistema
- Sin búsqueda en internet nativa (depende de external-context skill que delega a document-specialist)

---

### 1.3 `open-gsd/get-shit-done-redux` — El Más Maduro y Battle-Tested

**Estructura detectada:**
- 33 agentes especializados con prefijos `gsd-` (gsd-planner, gsd-executor, gsd-verifier, etc.)
- 67 slash commands organizados en namespaces (ns-ideate, ns-manage, ns-project, ns-review, ns-workflow)
- SDK propio (@opengsd/gsd-sdk) con CLI (gsd-sdk query/run/init/auto)
- Phase-gated workflow: discuss → spec → plan → execute → validate → ship
- Persistencia de planes en `.plans/`
- Context budget management con warnings a 35%/25%
- Hooks de seguridad: prompt injection guard, read injection scanner, workflow guard
- 0 MCPs configurados
- Stack: Node.js >=22 + TypeScript + changesets + vitest

**ADN único:** Phase-gated workflow con gates en cada fase. Goal-backward verification (el verifier revisa el código real, no assertions). Deviation rules para executors (auto-fix bugs, auto-add missing functionality, auto-fix blocking issues). Analysis paralysis guard (5+ reads sin acción = stuck). Parallel wave execution con worktree isolation.

**Métricas:**
- Skills: 0 (no usa SKILL.md, usa agents/ + commands/)
- Agentes nombrados: 33
- Hooks: 13
- Commands: 67 slash commands
- MCPs: 0
- Plans persistence: `.plans/`
- SDK: disponible
- Total files: 1,956
- README: 14,202 bytes
- CHANGELOG: 196,824 bytes (el más histórico de los 4)

**PUNTOS FUERTES:**
- El más maduro (196KB de changelog = años de desarrollo battle-tested)
- SDK completo para control programático + CLI
- 33 agentes especializados covering research, planning, execution, verification, security, UI
- 67 slash commands con namespace routing (eficiente en tokens: 6 routers ~120 tokens vs 2150 flat)
- Persistent plans en `.plans/` versionables con git
- Context monitoring con session state recording automático
- Security hooks: prompt injection guard, read injection scanner, workflow guard
- Package legitimacy audit con slopcheck integration
- Fallback structural code review (external package)
- Webhook/git integration para planning commits
- Multi-runtime: Claude Code, OpenCode, Gemini CLI, Kilo, Codex, Copilot, Cursor, Windsurf

**PUNTOS DÉBILES:**
- No tiene SKILL.md files — no hay skills en el formato estándar
- No tiene MCPs
- AGENTS.md de 41 líneas (esquemático, no rico en detalle)
- CONTEXT.md de 91KB — demasiado para cargar en contexto al inicio de sesión
- Complejidad excesiva para uso personal
- Sin modo AFK/autónomo explícito
- Sin capacidades sudo/root/sistema
- Sin búsqueda en internet
- Curve de onboarding alta a pesar de "get-shit-done" branding

---

### 1.4 `alvinunreal/oh-my-opencode-slim` — El OpenCode-Nativo

**Estructura detectada:**
- 3 skills: `clonedeps`, `codemap`, `simplify`
- 9 agentes: orchestrator, explorer, oracle, designer, fixer, librarian, observer, council, councillor
- 13 hooks de lifecycle profundo
- 2 commands: `/goal`, `/auto-continue`
- 3 MCPs: context7, grep-app, websearch
- Schema JSON de 19KB para validación de configuración
- Stack: TypeScript + Bun (runtime) + Biome + ast-grep

**ADN único:** Filosofía "slim" (contexto mínimo, máximo impacto). Codemap skill para documentación automática del codebase. Clonedeps skill para inspeccionar código fuente de dependencias. Apply-patch hook con LCS rescue algorithm. Foreground fallback para rate limits. Todo continuation con max 5 inyecciones. Session goal management con herencia parent-child.

**Métricas:**
- Skills: 3
- Agentes nombrados: 9
- Hooks: 13
- Commands: 2
- MCPs: 3 (context7, grep-app, websearch)
- Total files: 348
- README: 42,792 bytes (el más completo en documentación)
- Schema: 19,239 bytes

**PUNTOS FUERTES:**
- El único optimizado nativamente para OpenCode (los demás son ports)
- JSON Schema para validar configuración (máxima robustez)
- Bun runtime = 10x más rápido que Node para hooks
- Codemap.md auto-generado para navegación eficiente del propio framework
- Hooks profundos: session.created, tool.execute.before/after, session.error, message.updated
- Background subagent orchestration V2 (beta)
- Interview system para requirements gathering estructurado
- Divoom TTY pixel art para agent introductions
- Skill permission system con allow/ask/deny rules
- Auto-update checker con background installation

**PUNTOS DÉBILES:**
- Solo 3 skills (limitado en cobertura)
- Sin modo AFK/autónomo
- Bun puede introducir incompatibilidades
- .slim/ como directorio de config es convención no estándar
- El más nuevo y menos battle-tested
- Sin capacidades sudo/root/sistema

---

## 2. Tabla Comparativa de Capacidades

```
CAPACIDAD                    SUPERPOWERS  OH-MY-CC   GSD-REDUX  OH-MY-OC-SLIM
────────────────────────────────────────────────────────────────────────────────
Skills count                    16           39          0           3
Agentes nombrados               4           19         33           9
Hooks                           2           18         13          13
Slash commands                   0           26         67           2
MCPs                            0            1          0           3
Missions/modos autónomos        ✗           RALPH      phase-gated  ✗
Plans persistidos               ✗           .omc/      .plans/      ✗
SDK extensible                  ✗           ✗          ✅           ✗
CLI binario                     ✗           ✗          ✅           ✗
Git worktrees                   ✅           ✗          ✗           ✗
TDD discipline                  ✅           ✗          MVP mode    ✗
JSON Schema config              ✗           ✗          ✗           ✅
Multi-harness                   8           2          8           1
Búsqueda internet               ✗           skill      ✗           MCP
Sudo/root                       ✗           ✗          ✗           ✗
Modo AFK/autónomo              parcial     RALPH       ✗           ✗
Runtime                        Shell/JS    Node/TS     Node/TS     Bun/TS
Madurez (changelog)          ⭐⭐⭐       ⭐⭐⭐       ⭐⭐⭐⭐⭐    ⭐⭐
README completeness           8KB         32KB        14KB        42KB
```

---

## 3. Decisión de Stack: Rust + TOML + Shell + Markdown

**Por qué Rust sobre Node/Bun/TypeScript:**

1. **Startup instantáneo:** Los hooks se disparan en CADA operación del agente. Con Node/Bun hay ~100-300ms de overhead que se acumula. Un binario Rust arranca en <5ms. Crítico para RALPH MODE donde hay decenas de operaciones por minuto.

2. **Binario único sin runtime dependencies:** No requiere Node.js, npm, ni Bun instalado. Instalación via `cargo install` o `curl | bash`. Funciona en servidores Ubuntu sin head.

3. **Manejo de child processes con privilegios:** Rust tiene primitives excellentes para spawnear procesos sudo, manejar pipes, y hacer I/O asíncrono con `tokio`.

4. **Type safety para configuración:** `serde` + `toml` = configuración tipada y validada. Podemos leer `apohara.toml` y garantizar que la estructura es correcta en compile time.

5. **Cross-platform nativo:** Linux/macOS/WSL sin cambios.

6. **Tu gusto personal por Rust está justificado técnicamente:** Para un daemon que maneja hooks, processes, y configuración, Rust es la elección correcta.

**Stack decidido:**

| Componente | Tecnología | Razón |
|------------|-----------|-------|
| Core daemon | Rust | Startup rápido, binario único, type safety |
| Hooks binary | Rust compilado | <5ms vs 100-300ms de Node |
| Skills | Markdown puro | Compatible con cualquier harness |
| Agentes | Markdown puro | Portable, editable por usuario |
| Config | TOML | humano-readable, validable con serde |
| MCP servers | npx (JS) + Rust wrapper | Los MCPs oficiales son Node.js |
| Installer | Shell script + curl | Una línea de instalación |

---

## 4. El Framework Definitivo: APOHARA

### 4.1 ADN Extraído de Cada Repo

```
DE superpowers:        → Flujo brainstorm→plan→subagent-loop
                        → Skill auto-trigger system
                        → Git worktrees
                        → Two-stage review (spec + quality)
                        → Hard-gate antes de implementar
                        → TDD para skills

DE oh-my-claudecode:   → RALPH mode (AFK persistence)
                        → 19 agentes especializados
                        → RALPLAN-DR consensus planning
                        → LLM Wiki persistente
                        → Multi-provider orchestration
                        → Skillify (aprender de sesiones)

DE get-shit-done:      → Plans persistidos en .plans/
                        → SDK propio con CLI
                        → 33 agentes especializados
                        → Phase-gated workflow
                        → Context budget management
                        → Security hooks

DE oh-my-opencode-slim:→ Filosofía slim (mínimo contexto)
                        → JSON Schema validación
                        → Codemap skill
                        → Clonedeps skill
                        → Session goal management
                        → Auto-continue todos
```

### 4.2 Qué ELIMINAMOS (carencias de los otros)

```
❌ TDD obligatorio de superpowers (interfiere con vibecoding iterativo)
❌ Overweight AGENTS.md/CONTEXT.md (>50KB = tokens quemados)
❌ Node.js runtime para hooks (lento, dependencias)
❌ Complejidad excesiva del SDK de GSD (overhead para uso personal)
❌ Ruby dependency de oh-my-claudecode para RALPH
❌ tmux obligatorio para features clave
❌ Mission system poco documentado de oh-my-claudecode
❌ Solo 3 skills de oh-my-opencode-slim
❌ Zero MCPs en superpowers y GSD
```

### 4.3 Qué AÑADIMOS (lo que ninguno tiene)

```
✅ RALPH MODE verdadero (sin Ruby, en Rust puro)
✅ MCPs nativos: brave-search, tavily (avanzado), filesystem, memory, github, shell-exec, jira, bright-data (web scraping)
✅ Permisos sudo/root explícitos y documentados
✅ Búsqueda en internet via brave-search + tavily + bright-data (3 opciones)
✅ HUD de terminal para Claude Code (usage stats, context, tokens, costo)
✅ Flujo brainstorm→plan→ralph sin interrupciones
✅ Skills slim (máx 200 líneas por SKILL.md)
✅ AGENTS.md máximo 8KB (lo esencial, no más)
✅ Plan persistence en .plans/ (versionable con git)
✅ CLI binario instalable con una línea
```

---

## 5. Arquitectura de APOHARA

```
apohara-framework/
├── Cargo.toml                    # Workspace Rust
├── apohara.toml                  # Config global (TOML validado con schema)
├── apohara.schema.json           # JSON Schema para validación
├── install.sh                    # Installer universal (una línea)
├── CLAUDE.md                     # Configuración principal (máx 8KB)
├── AGENTS.md                     # Definición de agentes (máx 8KB)
├── README.md                     # Documentación
│
├── .claude-plugin/               # Plugin Claude Code
│   ├── plugin.json
│   └── settings.json
│
├── .opencode/                    # Plugin OpenCode
│   ├── config.json
│   └── INSTALL.md
│
├── src/                          # Core Rust
│   ├── main.rs                   # Entry point: daemon, hook, run, shell
│   ├── lib.rs
│   ├── config.rs                 # TOML loader + schema validation
│   ├── hooks/
│   │   ├── mod.rs
│   │   ├── session_start.rs     # Inyecta contexto al iniciar sesión
│   │   ├── pre_tool.rs          # Pre-tool enforcement
│   │   ├── post_tool.rs         # Post-tool verification
│   │   └── notification.rs      # Notificaciones del sistema
│   ├── agents/
│   │   ├── mod.rs
│   │   ├── dispatcher.rs        # Orquestador de subagentes
│   │   └── ralph.rs             # Agente RALPH (AFK mode)
│   ├── skills/
│   │   ├── mod.rs
│   │   └── loader.rs            # Auto-detección y carga lazy
│   ├── mcp/
│   │   ├── mod.rs
│   │   ├── browser.rs           # MCP: brave-search + tavily
│   │   ├── filesystem.rs         # MCP: filesystem con sudo
│   │   ├── memory.rs            # MCP: memoria persistente
│   │   ├── shell.rs             # MCP: shell execution privilegiado
│   │   ├── jira.rs              # MCP: Jira Cloud integration
│   │   └── bright_data.rs       # MCP: web scraping con unlocker
│   └── plan/
│       ├── mod.rs
│       ├── parser.rs            # Parser de planes .md
│       └── executor.rs          # Ejecutor de tareas
│
├── skills/                       # Skills en Markdown (auto-trigger)
│   ├── brainstorming/SKILL.md
│   ├── writing-plans/SKILL.md
│   ├── ralph-mode/SKILL.md      # ★ CLAVE: modo AFK
│   ├── autonomous-execution/SKILL.md
│   ├── web-research/SKILL.md
│   ├── system-operations/SKILL.md
│   ├── subagent-dispatch/SKILL.md
│   ├── code-review/SKILL.md
│   ├── git-worktrees/SKILL.md
│   ├── systematic-debugging/SKILL.md
│   ├── finishing-branch/SKILL.md
│   └── verification/SKILL.md
│
├── agents/                       # Agentes命名ados
│   ├── ralph.md                  # ★ Agente de vibecoding AFK
│   ├── architect.md
│   ├── implementer.md
│   ├── reviewer.md
│   ├── debugger.md
│   ├── researcher.md
│   └── ops.md
│
├── .plans/                       # Plans persistentes (versionables)
│   └── .gitkeep
│
├── commands/                     # Slash commands
│   ├── ralph.md
│   ├── plan.md
│   ├── review.md
│   ├── debug.md
│   └── done.md
│
├── hooks/                        # Thin wrappers → Rust binary
│   ├── session-start.sh
│   ├── pre-tool-call.sh
│   ├── post-tool-call.sh
│   └── notification.sh
│
├── .apohara/                     # ★ NUEVO: Estado del HUD
│   └── state.json                 # Context, tokens, cost, agents
│
├── hud/                          # ★ NUEVO: Terminal HUD scripts
│   └── apohara-hud.mjs           # Statusline para Claude Code
│
└── docs/
    ├── RALPH-MODE.md
    ├── SKILLS.md
    ├── AGENTS.md
    ├── MCPS.md
    ├── HUD.md                    # ★ NUEVO: Terminal HUD con usage stats
    └── INSTALL.md
```

---

## 6. Mapa de Capacidades Finales

```
SKILLS (12 total):
  brainstorming, writing-plans, ralph-mode, autonomous-execution,
  web-research, system-operations, subagent-dispatch, code-review,
  git-worktrees, systematic-debugging, finishing-branch, verification

AGENTES (7 nombrados):
  ralph (AFK execution), architect (design), implementer (tasks),
  reviewer (code), debugger (troubleshoot), researcher (web), ops (sudo)

MCPs (8 configured):
  brave-search (web rápido), tavily (búsqueda avanzada),
  filesystem (disk), memory (sessions), github (PRs/CI),
  shell-exec (privileged), jira (issue management),
  bright-data (web scraping/unblocking)

SLASH COMMANDS (5):
  /ralph, /plan, /review, /debug, /done

HOOKS (4 lifecycle + 13 opencode deep hooks):
  SessionStart, PreTool, PostTool, Notification
  + OpenCode: session.created/deleted, tool.execute.before/after,
    session.error, message.updated, command.execute.before, system.transform

TERMINAL HUD (Statusline Claude Code):
  [APOHARA] repo:X branch:X | ralph:X/X | ctx:[██░░]XX% | tokens:XXX/XXX |
  agents:X | todos:X/X | $XX.XX

FLUJO PRINCIPAL:
  brainstorming → plan → ralph (AFK hasta completar)
```

---

## 7. Stack Detallado

```
LENGUAJE:    Rust (core daemon + hooks)
CONFIG:      TOML + JSON Schema
SKILLS:      Markdown puro
AGENTES:     Markdown puro
RUNTIME:     Binario único (no dependencies)
MCP SERVERS: npx (Node.js) + Rust wrapper
INSTALLER:   curl -sSL ... | bash
HARNESSES:   Claude Code + OpenCode (ambos soportados)
```