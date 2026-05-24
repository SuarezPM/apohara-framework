# DECISIONS.md — Decisiones Técnicas de APOHARA

> Documentación de decisiones arquitectónicas y su rationale.

## Decisión 1: Rust para Core + Markdown para Skills

**Decisión:** El core daemon y hooks se escriben en Rust. Los skills/agentes/docs en Markdown.

**Rationale:**
- Hooks se disparan en CADA operación del agente. Rust: <5ms startup vs 100-300ms Node/Bun.
- Skills en Markdown = portable entre harnesses (Claude Code, OpenCode, etc.)
- Binario único sin runtime dependencies = instalación simple

**Alternativas consideradas:**
- Node.js: Más lento, más dependencias, pero más skills disponibles
- Bun: Rápido pero runtime puede dar incompatibilidades

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 2: RALPH Mode Sin Dependencias Externas

**Decisión:** RALPH mode se implementa en Rust puro, sin Ruby ni Node.

**Rationale:**
- Eliminar Ruby dependency simplifica instalación
- Rust tiene mejor manejo de procesos hijos y persistencia
- Más rápido y confiable para ejecución prolongada

**Alternativas consideradas:**
- Ruby (como oh-my-claudecode): Dependencia extra, más lento
- Node: Más ecosistema pero más overhead

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 3: TOML para Configuración

**Decisión:** Configuración en TOML con JSON Schema para validación.

**Rationale:**
- TOML es legible y estructurado (mejor que YAML para configs simples)
- JSON Schema permite validación en compile-time
- serde + toml = type-safe parsing

**Alternativas consideradas:**
- YAML: Más flexible pero prone a errores de indentación
- JSON: Más verbose para humanos
- HCL: Bueno pero menos soporte en Rust

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 4: 8 MCPs, No Cero

**Decisión:** Configurar 8 MCPs: brave-search, tavily, filesystem, memory, github, shell-exec, jira, bright-data.

**Rationale:**
- Los 4 repos de referencia: 3 tienen 0 MCPs, 1 tiene 1 MCP
- La combinación de brave+tavily+bright-data cubre todos los casos de búsqueda web
- github + jira cubren gestión de proyectos
- filesystem + shell-exec + memory = operasi dasar terpenuhi

**Escalabilidad:** Si se necesitan más MCPs, se añaden como módulos Rust separables.

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 5: Skills Slim (Máx 200 líneas)

**Decisión:** Cada skill máximo 200 líneas de Markdown.

**Rationale:**
- Skills más pequeños = más fácil de entender y mantener
- Evita el problema de oh-my-claudecode (39 skills = overwhelm)
- 12 skills es suficiente para cubrir el flujo completo

**Excepciones:** Skills muy técnicos pueden exceder si hay documentación necesaria.

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 6: Plans en `.plans/`, No en `.omc/` Ni `.plans/` de GSD

**Decisión:** Persistir planes en directorio `.plans/` versionable con git.

**Rationale:**
- `.plans/` vs `.omc/` (oh-my-claudecode): más claro y específico
- vs GSD: APOHARA usa el mismo `.plans/` para compatibilidad conceptual
- Versionable = podemos hacer git diff, rollback, etc.

**Formato:** Markdown con frontmatter YAML para metadata.

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 7: AGENTS.md Máximo 8KB

**Decisión:** Documentación de agentes limitada a 8KB máximo.

**Rationale:**
- oh-my-claudecode tiene AGENTS.md de ~20KB = demasiado para cargar al inicio
- APOHARA prioriza esencial = menor contexto burned
- Detalle completo en docs/AGENTS.md (este es el resumen)

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 8: HUD como Statusline, No Panel Lateral

**Decisión:** Terminal HUD implementada como statusline de Claude Code, no como panel lateral tmux obligatorio.

**Rationale:**
- Statusline = menos intrusivo, siempre visible
- Panel lateral tmux es opt-in para usuarios que lo quieran
- Compatibilidad con terminals que no son tmux

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 9: No TDD Obligatorio

**Decisión:** No imponer TDD como disciplina, pero verification skill ejecuta tests automáticamente.

**Rationale:**
- TDD strict de superpowers interfiere con vibecoding iterativo
- Verification sigue existiendo para garantizar calidad
- El developer decide su flujo, APOHARA verifica el resultado

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 10: Git Worktrees Para Aislamiento

**Decisión:** Usar Git worktrees para features grandes, no branches locales simples.

**Rationale:**
- Worktrees = trabajo paralelo real (múltiples directories)
- Más seguro que múltiples branches en mismo repo
- superpowers ya lo usa = patrón validado

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 11: Slash Commands Solo Los Esenciales (5)

**Decisión:** 5 slash commands: `/ralph`, `/plan`, `/review`, `/debug`, `/done`.

**Rationale:**
- get-shit-done tiene 67 commands = overkill
- Solo 2 commands (oh-my-opencode-slim) = muy limitados
- 5 = suficiente para el flujo principal sin abrumar

**Extensibilidad:** Más commands se pueden agregar como plugins.

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 12: Zero-Third-Party-Dependencies Policy

**Decisión:** El core daemon no tiene dependencias de terceros.

**Rationale:**
- Más seguro, menos vulnerabilidades
- Startup más rápido
- Más fácil de auditar

**Excepciones:** MCP servers pueden usar npm packages.

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 13: Hooks en Rust, No Shell Scripts

**Decisión:** Los hooks se compilan como binarios Rust, no shell scripts.

**Rationale:**
- Shell scripts = parsing inconsistent, depende de bash version
- Rust = type-safe, rápido, portable
- Hooks críticos para performance (PreTool, PostTool)

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 14: Memory Persistente con SQLite

**Decisión:** MCP memory usa SQLite local en `.apohara/memory.db`.

**Rationale:**
- SQLite = simple, no server separado
- Persiste entre sesiones
- Fácil de respaldar (un archivo)

**Alternativas:**
- Redis: Más rápido pero requiere server
- Files: Más lento para queries

**Fecha:** Mayo 2026
**Status:** Aceptada

---

## Decisión 15: OpenCode Primario, Claude Code Secundario

**Decisión:** El framework se optimiza primero para OpenCode, luego se adapta a Claude Code.

**Rationale:**
- OpenCode tiene menos features built-in = más necesidad del framework
- CLAUDE.md complemento permite migración fácil
- Los 2 harnesses son prioridad (no 8 como superpowers)

**Fecha:** Mayo 2026
**Status:** Aceptada