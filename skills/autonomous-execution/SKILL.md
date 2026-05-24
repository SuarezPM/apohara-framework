---
name: autonomous-execution
description: Use when an approved plan must be executed task-by-task without interruptions — after writing-plans approval or inside ralph-mode — applying execute → verify → atomic commit per task.
---

# AUTONOMOUS-EXECUTION

## Overview

La mecánica de ejecutar un plan aprobado tarea-por-tarea: **execute → verify → commit → log**, una tarea
a la vez. Para el modo AFK (cuándo persistir vs frenar sin supervisión) → **REQUIRED SUB-SKILL:**
`ralph-mode`. Para confirmar cada tarea → **REQUIRED SUB-SKILL:** `verification`.

## Soporte del binario

`apohara ralph` ES el ejecutor autónomo:
- `apohara ralph start <plan>` — extrae los checkboxes del plan a `.apohara/ralph-state.json`.
- `apohara ralph done [n]` — marca una tarea hecha (loguea a `.plans/RALPH-LOG.md`).
- `apohara ralph block n "<razón>"` — marca bloqueada (no detiene el run).
- `apohara ralph status` — progreso done/total.

## El loop

```
apohara ralph start <plan>
por cada tarea pendiente:
  1. Implementá los cambios de esa tarea (solo esa)
  2. Verificá con su comando (ver skill verification)
  3. Verde → commit atómico → apohara ralph done
  4. Irreversible/blocker → apohara ralph block n "<razón>" → siguiente tarea
```

## Commits atómicos

Uno por tarea: self-contained, pasa su verificación, mensaje claro del qué y por qué.
`feat(...)`, `fix(...)`, `chore(...)`, `test(...)`.

## Manejo de errores

| Situación | Acción |
|-----------|--------|
| Verify falla (recuperable) | Arreglá y re-verificá (no avances con rojo) |
| Decisión irreversible/ambigua | Regla de reversibilidad de `ralph-mode` → `ralph block`, seguí |
| Error inesperado | **REQUIRED SUB-SKILL:** `systematic-debugging` (root cause antes de fixear) |

## Reglas
- **No marques `done` sin verde** — es fake progress (ver `verification`).
- **No frenes el run entero** por una tarea — bloqueala y avanzá el resto.
- Un commit por tarea, no un mega-commit al final.
