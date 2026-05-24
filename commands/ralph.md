---
description: Activa RALPH MODE (ejecución autónoma AFK) sobre un plan; sin args usa el plan más reciente.
argument-hint: "[plan-file]"
---

# /ralph - Activa modo AFK

Activa RALPH MODE para ejecución autónoma sin interrupciones.

## Uso

```
/ralph
/ralph [plan-file]
/ralph --status
```

## Descripción

Inicia el modo de ejecución autónoma. Si se especifica un archivo de plan, lo ejecuta. Si no, busca el plan más reciente en `.plans/`.

RALPH MODE ejecuta todas las tareas del plan sin pedir confirmación, manteniendo persistencia entre sesiones hasta completar todas las user stories.

## Ejemplos

```
/ralph                           # Ejecuta el plan más reciente
/ralph implement-auth            # Ejecuta .plans/implement-auth.md
/ralph --status                  # Muestra estado actual de RALPH
```

## Flags

| Flag | Descripción |
|------|-------------|
| `--status` | Muestra progreso actual, tareas completadas y pendientes |

## Integración con Skills

Este comando invoca automáticamente el skill `ralph-mode` que:
1. Carga el plan especificado o el más reciente
2. Activa el modo de ejecución autonomous-execution
3. Persiste el estado en `.apohara/ralph-state.json`
4. Recupera la sesión automáticamente si se corta

## Ver también

- `/plan` - Generar plan de implementación
- `/done` - Finalizar trabajo y crear PR
- `skills/ralph-mode/SKILL.md` - Documentación técnica del modo AFK