# APOHARA Framework — Roadmap (post R1–R5)

> **Actualizado:** 2026-05-24, tras implementar el roadmap Rust-real R1–R5.
> Este documento reemplaza la versión generada por @oracle, que describía el estado **anterior**
> (el esqueleto no funcional). Acá el estado **real** del código + el plan hacia adelante.

## 0. Resumen ejecutivo

El motor está construido. En la sesión R1–R5 el binario `apohara` pasó de `println! + TODO` a un
orquestador funcional: **93 tests, 0 warnings**, instalado como plugin de Claude Code con los hooks
disparando en vivo. El roadmap original (de @oracle) apuntaba a capacidades que **ahora existen**, y
omitía la prioridad #0 que resultó ser la clave: volver funcional el core Rust.

El próximo salto de valor **no es más Rust**: es **contenido (skills/agents), docs y seguridad de
prompts**. Ver §4 (tiers).

---

## 1. Estado real de APOHARA (qué hace el código hoy)

| Capacidad | Estado | Dónde (código) |
|-----------|--------|----------------|
| Config tipada (serde + validación + `${ENV}` + cascada) + `apohara check` | 🟢 Hecho (R1) | `src/config.rs`, `src/main.rs` |
| Hooks en Rust por stdin: session-start, **pre-tool (bloquea)**, post-tool, notification, **stop** | 🟢 Hecho (R2/R4) | `src/hooks/`, `hooks/hooks.json` |
| Cliente MCP real (JSON-RPC stdio) + daemon que spawnea servers + IPC (`call`/`status`) | 🟢 Hecho (R3) | `src/mcp/{protocol,client}.rs`, `src/daemon/{mod,ipc}.rs` |
| RALPH mode: estado persistente + comandos + gate `stop` (AFK) | 🟢 Hecho (R4) | `src/ralph/`, `src/hooks/stop.rs` |
| Statusline/HUD en Rust (barra de contexto coloreada) | 🟡 Base hecha (R5) | `src/statusline.rs` |
| Instalable como plugin (marketplace + install.sh cablea statusLine) | 🟢 Hecho | `.claude-plugin/marketplace.json`, `install.sh` |
| Librería programática (`apohara_lib` con módulos públicos + tests) | 🟡 De facto | `src/lib.rs` |
| Skills / Agents / Commands (markdown) | 🔴 Delgado | `skills/`, `agents/`, `commands/` |
| Subcomandos `run` / `shell` / `plan` | 🔴 Stub | `src/main.rs` (no estaban en el roadmap Rust-real) |

**CLI actual:** `version`, `check`, `hook <evento>`, `daemon`, `call`, `status`, `ralph {start,status,done,block}`, `statusline`. Stubs: `run`, `shell`, `plan`.

**Números reales (corrigen la tabla vieja):**

| | Skills | Agents | Hooks (eventos) | MCPs | Commands | Core |
|---|---|---|---|---|---|---|
| APOHARA (real, hoy) | 12 *(delgados)* | 7 *(delgados)* | **5 reales (Rust)** | 5 + **cliente/daemon real** | 5 | **binario Rust funcional** |

---

## 2. Referencia: qué tienen los 4 upstreams (para contraste)

| Repo | Fuerte en | Lo que APOHARA podría tomar |
|------|-----------|-----------------------------|
| **superpowers** | Skills metodológicas refinadas, TDD-para-skills, two-stage review | Calidad/profundidad de skills; TDD-para-skills |
| **oh-my-claudecode** | 39 skills, 19 agents, wiki, skillify, autoresearch, HUD avanzado | wiki, skillify, HUD presets |
| **get-shit-done** | Madurez (changelog enorme), 67 commands, SDK, phase-gated, **security hooks** | Security hooks (prompt-injection), phase workflow |
| **oh-my-opencode-slim** | Filosofía slim, JSON-schema config, codemap, interview system | codemap, interview |

> Nota honesta: los 4 le ganan a APOHARA en **madurez, cobertura de skills/agents y pulido**.
> APOHARA gana en **core nativo (Rust), daemon MCP real y RALPH sin Ruby/tmux** — ventaja
> arquitectónica, no de adopción.

---

## 3. Gaps reales restantes (cruzados con el código)

### Parcialmente hechos (cerrar lo empezado)
- **HUD avanzado** — base en `src/statusline.rs`; faltan **presets** (minimal/focused/full) y multi-line de agents.
- **Context budget** — hay aviso **visual** (barra coloreada por %); falta umbral/alerta. (El "auto-compact a 70%" **no es viable** desde el binario: un hook no puede disparar `/compact`; lo honesto es el aviso o un nudge por `additionalContext`.)
- **Security** — el pre-tool **bloquea comandos Bash peligrosos** (regex), pero falta el **prompt/read-injection guard** (detectar "ignore all previous instructions", tags `<system>`, etc.) que piden los upstreams.
- **SDK** — `apohara_lib` ya expone la API a nivel librería; falta (si se quiere) una capa de alto nivel (`execute_plan`, `run_phase`).

### Pendientes genuinos (no tocados)
`wiki` · `skillify` · `TDD-para-skills` · `interview system` · `phase-gated workflow` · `autoresearch` · `codemap` · `deep-interview` · `fallow review` · `67 commands` · `notifications Telegram/Discord/Slack`.

---

## 4. Tiers de implementación (re-priorizados dado el estado real)

### 🔴 Tier 1 — Cerrar lo que el motor habilitó (alto valor, bajo costo)
1. **Engordar skills/agents (contenido).** El gap más real y más barato: hoy son cáscaras markdown. Aplicar el estándar de superpowers (TDD-para-skills) a los propios skills de APOHARA.
2. **HUD presets** (minimal/focused/full + multi-line). La base ya existe en `statusline.rs`.
3. **README + demo/gif + docs consistentes.** Prerequisito para visibilidad ("repo of the day"); hoy casi inexistente.

### 🟡 Tier 2 — Seguridad y conocimiento
4. **Prompt-injection guard** — hook (`UserPromptSubmit`/read) que escanee patrones maliciosos. Complementa el pre-tool de comandos. (Lo que get-shit-done ya tiene probado.)
5. **wiki** o **skillify** (elegir uno) — persistencia/captura de conocimiento. *Nota:* engram ya cubre memoria externamente, así que el valor incremental es menor.

### 🟢 Tier 3 — Workflow avanzado (caro, ROI dudoso para uso personal)
6. phase-gated workflow, deep-interview, autoresearch, codemap, 67 commands. El roadmap original ya advierte "no implementar todo"; aplican acá.

### Bajados de prioridad vs. el roadmap original
- **SDK aparte** — `apohara_lib` ya es la librería.
- **67 commands** — quema tokens; 5-10 buenos > 67.

---

## 5. Correcciones al roadmap original (de @oracle)

Cosas que el documento previo afirmaba y que el código contradice:

1. **Foto desactualizada:** describía "4 hooks shell / framework Rust aspiracional / 5 MCPs stub". Hoy: 5 hooks Rust reales, daemon MCP funcional, 93 tests.
2. **Confundía cantidad con calidad:** elogiaba "12 skills bien diseñadas". Realidad: skills delgados; ese es el gap subestimado.
3. **Hooks blocking vs advisory:** recomendaba hooks *advisory, no blocking*; pero el pre-tool que construimos **bloquea** (con lista conservadora + `max_iterations` como escape). Decisión consciente, documentada.
4. **Auto-compact vía hook:** no es implementable como se describía; solo aviso visual o nudge.
5. **Omitía la prioridad #0:** "hacer funcional el core" no figuraba en ninguna fase — y era lo decisivo.

---

*Roadmap vivo. Estado: R1–R5 completos. Próximo foco sugerido: Tier 1 (contenido de skills + HUD presets + docs).*
