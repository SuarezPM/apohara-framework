# CLAUDE.md — Configuración APOHARA para Claude Code

> Complemento al CLAUDE.md raíz. Esta configuración es específica para Claude Code.

## Configuración Global

```json
{
  "model": "sonnet",
  "temperature": 0.7,
  "maxTokens": 4096
}
```

## Directorios Clave

```
~/.apohara/          # Estado del framework
.plans/              # Plans de implementación
.skills/             # Skills disponibles
.agents/             # Definiciones de agentes
```

## Comandos Disponibles

| Comando | Descripción |
|---------|-------------|
| `/ralph` | Activa modo AFK (ejecución autónoma) |
| `/plan` | Genera plan de implementación |
| `/review` | Solicita code review |
| `/debug` | Activa debugging sistemático |
| `/done` | Finaliza trabajo y crea PR |

## Hooks de Sesión

APOHARA inyecta contexto automáticamente al inicio de cada sesión:
- Plan activo desde `.plans/`
- Estado de RALPH si está corriendo
- Skills relevantes según el contexto

## Sistema de Permisos

```
ALLOW:  shell commands, git ops, file read/write, npm/cargo
ASK:    sudo, systemctl, network changes, secrets
DENY:   destructive ops sin validación
```

## Variables de Entorno

```bash
APOHARA_PLAN=<plan-file>     # Plan activo
APOHARA_MODE=<mode>          # brainstorming|planning|execution|review
APOHARA_RALPH_STATE=<path>   # Estado de RALPH
APOHARA_HUD=<0|1>            # Activar terminal HUD
```

## Integración Terminal HUD

El HUD muestra en la statusline de Claude Code:
```
[APOHARA] repo:{name} branch:{branch} | ralph:{done}/{total} | ctx:{bar}{pct}%
```

Activar: `APOHARA_HUD=1` en environment.

## Skills Auto-Trigger

Los skills se cargan automáticamente según el contexto:
- `brainstorming` → Al inicio de proyectos nuevos
- `writing-plans` → Cuando usuario pide plan
- `ralph-mode` → Con `/ralph` o detección de modo AFK
- `code-review` → Con `/review`
- `systematic-debugging` → Con `/debug`
- `finishing-branch` → Con `/done`

## Límites de Contexto

- Warning: 70% del contexto usado
- Critical: 85% del contexto usado
- Al llegar a 70%: hacer compact automáticamente
- No agregar más de 5 items a la vez al contexto

## Git Worktrees

Para features grandes, APOHARA crea worktrees automáticamente:
```bash
# Crear worktree para feature
apohara worktree create mi-feature

# Listar worktrees activos
apohara worktree list

# Limpiar worktree
apohara worktree cleanup mi-feature
```

## Troubleshooting

**Claude se queda sin contexto:**
→ Ejecutar `/ralph --compact` para compactar

**RALPH se corta a mitad:**
→ Ejecutar `/ralph` de nuevo, recupera automáticamente

**Skills no se cargan:**
→ Verificar que `skills/` existe en el proyecto
→ Revisar `APOHARA_SKILLS_PATH`