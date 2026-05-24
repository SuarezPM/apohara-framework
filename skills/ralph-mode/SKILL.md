---
name: ralph-mode
description: Use when the user wants autonomous AFK execution of a plan without supervision — triggers like "ralph", "afk", "dale", "go", "ejecuta", or when the user steps away ("me voy", "brb"), or to run a multi-task plan unattended.
---

# RALPH-MODE SKILL

## TRIGGER
Activar con cualquiera de:
- Palabra clave: "ralph", "afk", "go", "ejecuta", "dale", "/ralph"
- Usuario indica que se va ("me voy", "brb", "afk")
- Sesión de trabajo intensivo sin supervisión

## COMPORTAMIENTO

### Core Rules

1. **NUNCA preguntar** — Implementar con mejor esfuerzo, continuar ante errores recuperables
2. **NUNCA detenerse** ante errores recuperables — log y proceed
3. **Cycle**: implementar → verificar → commit → siguiente

### Execution Loop

```
WHILE tasks remaining:
  1. Pop siguiente task
  2. Implementar cambios
  3. Verificar con comando específico
  4. Si OK → commit atómico
  5. Si error recuperable → log, retry, o skip con理由
  6. Si error bloqueante → RALPH BLOCKED notification + stop
END
```

### Privilegios sudo

Si una task requiere sudo:
1. Documentar en RALPH-LOG con timestamp
2. Ejecutar con privilegio elevado
3. Verificar efecto
4. Continuar

### Notifications

```
RALPH: Starting execution of [N] tasks
RALPH: [N/M] completed — [task name]
RALPH BLOCKED: [reason] at [timestamp]
RALPH COMPLETE: All tasks finished, [N] commits made
```

### Ralph Log Location

```
/tmp/ralph-log-[YYYYMMDD-HHMMSS].md
```

### Commit Convention

```
[RALPH] [short description]
- [files changed]
- [verification result]
```

## ERROR RECOVERY

| Error Type | Action |
|------------|--------|
| Syntax error | Fix if obvious, else BLOCKED |
| Missing dep | Install, continue |
| Test failure | Investigate 30s, then BLOCKED |
| Permission denied | sudo retry |
| Network failure | Retry 3x, then BLOCKED |

## AUTO-CONTINUE

Después de RALPH COMPLETE, esperar 60s por respuesta del usuario. Si no hay respuesta, enviar resumen y esperar instrucciones.

## INTEGRATION

Ralph-mode internally invokes:
- autonomous-execution para el execution loop
- system-operations para sudo tasks
- verification para cada checkpoint
