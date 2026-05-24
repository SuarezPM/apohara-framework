# HUD — Statusline de APOHARA

El HUD es la statusline de Claude Code, renderizada por el subcomando Rust `apohara statusline`.
Lee por stdin el JSON que Claude Code pasa a los comandos de statusLine y dibuja una línea.

## Formato

```
[APOHARA] <repo> | ralph <done>/<total> | ctx <barra><pct>% | $<costo> | <modelo>
```

Ejemplo: `[APOHARA] apohara | ralph 3/8 | ctx ▕███░░▏42% | $0.12 | Opus`

- El segmento `ralph N/M` aparece solo si hay un run RALPH activo (`.apohara/ralph-state.json`).
- La barra de contexto se colorea: verde (<60%), amarillo (<85%), rojo (≥85%).

## Fuentes de datos

| Segmento | Origen |
|----------|--------|
| repo | `workspace.repo.name` del stdin (fallback: basename de `workspace.current_dir`) |
| ralph N/M | `.apohara/ralph-state.json` (ver RALPH mode) |
| ctx % | `context_window.used_percentage` del stdin (input-only; coincide con la barra nativa) |
| costo | `cost.total_cost_usd` del stdin |
| modelo | `model.display_name` del stdin |

## Instalación

`install.sh` cablea la statusline en `~/.claude/settings.json` (con backup `.bak-<ts>`):

```json
{
  "statusLine": {
    "type": "command",
    "command": "~/.apohara/bin/apohara statusline",
    "padding": 0
  }
}
```

(El `command` usa la ruta absoluta resuelta. La statusLine no es un componente de plugin, así que va en
los settings del usuario, no en el plugin; por eso no aplica `${CLAUDE_PLUGIN_ROOT}`.)

## Notas

- El statusline siempre sale con código 0 (fail-safe): un stdin inválido produce una línea mínima `[APOHARA]`.
- Se invoca tras cada mensaje del asistente, `/compact`, cambio de permission mode o toggle de vim
  (debounce 300ms). Es un binario Rust → arranque rápido, sin penalización de Node.
