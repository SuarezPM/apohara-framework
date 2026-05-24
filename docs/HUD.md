# HUD.md — Terminal HUD para Claude Code

## Overview

El Terminal HUD es una statusline que muestra en tiempo real:
- Repositorio y branch actual
- Progreso de RALPH mode
- Uso de contexto (barra visual)
- Contador de tokens
- Agentes activos
- Costo acumulado de la sesión

## Instalación

### Requisitos
- Claude Code instalado
- Terminal compatible con escape sequences
- `tmux` recomendado (opcional)

### Paso 1: Clonar/Descargar HUD script

```bash
mkdir -p ~/.apohara/hud/
curl -fsSL https://raw.githubusercontent.com/apohara/apohara-framework/main/hud/apohara-hud.mjs -o ~/.apohara/hud/apohara-hud.mjs
chmod +x ~/.apohara/hud/apohara-hud.mjs
```

### Paso 2: Configurar Claude Code

En `CLAUDE.md` o tu config:

```json
{
  "terminal": {
    "statusline": {
      "left": "[APOHARA] repo:{repo} branch:{branch}",
      "right": "ralph:{ralph_done}/{ralph_total} | ctx:{ctx_bar}{ctx_pct}% | ${cost}"
    }
  }
}
```

O mediante variable de entorno:

```bash
export APOHARA_HUD=1
export APOHARA_HUD_FORMAT="repo:{repo} branch:{branch} | ralph:{done}/{total} | ctx:{bar}{pct}% | ${cost}"
```

## Formato de la Statusline

```
[APOHARA] repo:mi-proyecto branch:feature-auth | ralph:3/8 | ctx:[████░]67% | tokens:12K/20K | agents:2 | $0.23
```

### Variables Disponibles

| Variable | Descripción | Ejemplo |
|----------|-------------|---------|
| `{repo}` | Nombre del repositorio | mi-proyecto |
| `{branch}` | Branch actual | feature-auth |
| `{ralph_done}` | Tareas RALPH completadas | 3 |
| `{ralph_total}` | Total tareas RALPH | 8 |
| `{ctx_bar}` | Barra visual contexto | [████░] |
| `{ctx_pct}` | Porcentaje contexto | 67 |
| `{tokens}` | Tokens usados/limit | 12K/20K |
| `{agents}` | Agentes activos | 2 |
| `{cost}` | Costo acumulado USD | $0.23 |
| `{todos}` | Todos pendientes | 5/12 |
| `{plan}` | Plan activo | implement-auth |

## Configuración Avanzada

### Modo Compacto

```bash
export APOHARA_HUD=1
export APOHARA_HUD_COMPACT=1
# Output: [APO] r:3/8 c:67% $0.23
```

### Colores

```bash
# Habilitar colores ANSI
export APOHARA_HUD_COLOR=1

# Tema personalizado
export APOHARA_HUD_THEME=dracula
```

### Actualización

El HUD se actualiza:
- Cada 30 segundos (background)
- Después de cada tool call (inmediato)
- En cambios de branch/plan (inmediato)

## Panel Lateral (tmux)

Si usas tmux, puedes tener un panel dedicado al HUD:

```bash
# En .tmux.conf
bind-key H split-window -h -p 40 "tail -f ~/.apohara/state.json"
```

O ejecuta manualmente:
```bash
tmux split-window -h "watch -n 1 cat ~/.apohara/state.json"
```

## Estado en `.apohara/state.json`

```json
{
  "repo": "mi-proyecto",
  "branch": "feature-auth",
  "ralph": {
    "active": true,
    "done": 3,
    "total": 8,
    "current_task": "Implementar auth middleware"
  },
  "context": {
    "pct": 67,
    "bar": "[████░]",
    "tokens": 12000,
    "limit": 20000
  },
  "agents": 2,
  "cost": 0.23,
  "plan": "implement-auth",
  "todos": {
    "done": 5,
    "total": 12
  }
}
```

## Widgets Disponibles

### 1. Statusline Principal
- Posición: Top o bottom de terminal
- Actualización: Real-time

### 2. Panel Lateral (tmux)
- Ancho: 40%
- Contenido: JSON state formateado
- Auto-scroll: Sí

### 3. Notifications
- Sistema: Native OS notifications
- Triggers: RALPH task complete, errors, cost threshold

## Integración con /ralph

Cuando ejecutas `/ralph`, el HUD muestra el progreso:

```
[RALPH] Ejecutando plan: implement-auth
[RALPH] Tarea 3/8: Implementar auth middleware
[RALPH] ████████████░░░░░░░░░░ 60%
```

## Troubleshooting

**HUD no aparece:**
→ Verificar que APOHARA_HUD=1
→ Reiniciar Claude Code
→ Revisar permissions del script

**Colores no funcionan:**
→ Verificar terminal soporta ANSI
→ Export TERM=xterm-256color

**Estado desactualizado:**
→ El HUD es polling-based, delay máximo 30s
→ Para forzar update: touch ~/.apohara/state.json

**Costo incorrecto:**
→ El costo es estimado basado en tokens
→ Revisar vars de pricing en config

## Personalización Completa

```bash
# Ejemplo: Solo mostrar lo crítico
export APOHARA_HUD_FORMAT="{repo} | {ctx_bar}{ctx_pct}% | ${cost}"

# Ejemplo: Full info
export APOHARA_HUD_FORMAT="[APOHARA] {repo}:{branch} | r:{done}/{total} | c:{bar}{pct}% | t:{tokens} | a:{agents} | ${cost}"
```