# Cómo probar APOHARA Framework

Guía práctica para verificar APOHARA de punta a punta. Todos los comandos están probados.

## Requisitos
- **Rust** (`cargo`) — para compilar.
- **npx** (Node) — solo para la demo del daemon MCP (servers `@modelcontextprotocol/*`).
- **jq** — opcional, para el cableado de la statusline en `install.sh`.
- **`claude`** CLI — solo para probarlo como plugin de Claude Code.

---

## Parte 1 — CLI standalone (sin instalar el plugin)

### 1. Compilar y testear
```bash
cargo build --release
cargo test          # → 93 passed; 0 failed
cargo clippy        # → sin warnings
./target/release/apohara version   # → apohara 1.0.0
```

### 2. Config (`apohara check`)
```bash
# config mínima válida
printf '[framework]\nname="demo"\nversion="0.1"\n\n[[mcp]]\nname="shell"\ncommand="sh"\nenabled=true\n' > /tmp/a.toml
./target/release/apohara check --config /tmp/a.toml
# → [APOHARA] config OK (...) con resumen de framework/mcp/skills/agents
```
Fail-fast: si un MCP habilitado usa `${VAR}` y la variable no existe, `check` falla con un mensaje claro.

### 3. Hooks (leen JSON por stdin)
```bash
BIN=./target/debug/apohara   # o ./target/release/apohara
cargo build

# pre-tool BLOQUEA comandos peligrosos:
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"}}' | $BIN hook pre-tool
# → {"hookSpecificOutput":{"permissionDecision":"deny",...}}

# comando seguro → sin output (permite):
echo '{"tool_name":"Bash","tool_input":{"command":"ls -la"}}' | $BIN hook pre-tool

# session-start inyecta contexto repo/branch:
echo '{"source":"startup","cwd":"'"$PWD"'"}' | $BIN hook session-start

# fail-safe: stdin inválido → no rompe, exit 0:
echo 'no es json' | $BIN hook pre-tool; echo "exit=$?"
```

### 4. Daemon MCP + invocar tools (necesita npx)
```bash
printf '[[mcp]]\nname="memory"\ncommand="npx"\nargs=["-y","@modelcontextprotocol/server-memory"]\nenabled=true\n' > /tmp/mcp.toml
./target/release/apohara daemon --config /tmp/mcp.toml &
sleep 20   # el primer npx descarga el server

./target/release/apohara status
# → JSON con el server "memory" y sus 9 tools

./target/release/apohara call memory create_entities \
  --args '{"entities":[{"name":"Test","entityType":"demo","observations":["hola"]}]}'
./target/release/apohara call memory read_graph --args '{}'
# → el grafo con la entidad creada

kill -INT %1    # Ctrl-C apaga el daemon limpio
```

### 5. RALPH mode (AFK) + gate `stop`
```bash
printf '# Plan\n- [ ] tarea uno\n- [ ] tarea dos\n- [x] ya hecha\n' > /tmp/plan.md
./target/release/apohara ralph start /tmp/plan.md   # → RALPH: 3 tareas (1 ya hechas)
./target/release/apohara ralph status               # → 1/3 hechas, 2 pendientes; siguiente: #0

# el gate stop: mientras queden pendientes, BLOQUEA el "terminar":
echo '{"cwd":"'"$PWD"'"}' | ./target/release/apohara hook stop
# → {"decision":"block","reason":"RALPH: continuá con: tarea uno"}

./target/release/apohara ralph done   # marca la primera pendiente
./target/release/apohara ralph done
echo '{"cwd":"'"$PWD"'"}' | ./target/release/apohara hook stop; echo "exit=$?"
# → sin output, exit=0 (ya no quedan pendientes, permite terminar)
cat .plans/RALPH-LOG.md   # filas done #0, done #1
```

### 6. Statusline / HUD
```bash
echo '{"model":{"display_name":"Opus"},"workspace":{"repo":{"name":"apohara"}},"cost":{"total_cost_usd":0.12},"context_window":{"used_percentage":42}}' \
  | ./target/release/apohara statusline
# → [APOHARA] apohara | ctx ▕███░░░▏42% | $0.12 | Opus   (barra coloreada por %)
```

---

## Parte 2 — Como plugin de Claude Code (integración real)

### 1. Instalar
```bash
./install.sh
# compila release, copia el binario a ~/.apohara/bin y a bin/ del plugin,
# y cablea la statusline en ~/.claude/settings.json (con backup .bak-<ts>)
```

### 2. Registrar e instalar el plugin
```bash
claude plugin marketplace add /home/thelinconx/apohara-framework
claude plugin install apohara@apohara-marketplace
claude plugin validate .    # → ✔ Validation passed
```

### 3. Activar en una sesión
En el prompt de Claude Code:
```
/reload-plugins
```
(o reiniciá Claude Code). Deberías ver: `... plugins · ... skills · ... agents · ... hooks · ... MCP servers`.

### 4. Verificar que vive
- **Hooks activos:** cada tool call incrementa `~/.apohara/state.json` → `toolCalls`. El pre-tool bloquea `rm -rf /` si lo intentás.
- **Statusline:** la barra `[APOHARA] ...` aparece en tu terminal (reiniciá la sesión si no).
- **Comandos:** `/ralph`, `/plan`, `/review`, `/debug`, `/done`.
- **Agents:** ralph, architect, implementer, reviewer, debugger, researcher, ops.
- **MCP del plugin:** brave-search, tavily, filesystem, memory, github (brave/tavily necesitan `BRAVE_API_KEY`/`TAVILY_API_KEY`).

### Rollback / limpieza
```bash
# volver al statusline anterior:
cp ~/.claude/settings.json.bak-* ~/.claude/settings.json   # usá el backup que corresponda
# desinstalar el plugin:
claude plugin uninstall apohara@apohara-marketplace
# el cache del plugin copia todo el repo (incl. target/); para recuperar espacio:
rm -rf ~/.claude/plugins/cache/apohara-marketplace/apohara/*/target
```

---

## Qué deberías ver funcionando
Config validada · hooks que bloquean comandos peligrosos · un daemon que spawnea MCP servers reales y
ejecuta sus tools · RALPH que no te deja "terminar" hasta completar el plan · una statusline con barra de
contexto. Todo desde un único binario Rust.
