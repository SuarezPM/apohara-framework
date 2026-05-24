---
name: autonomous-execution
description: Use when an approved plan must be executed task-by-task without interruptions — after writing-plans approval or inside ralph-mode — applying execute → verify → atomic commit per task.
---

# AUTONOMOUS-EXECUTION SKILL

## TRIGGER
Plan aprobado por usuario, listo para ejecución sin interrupciones. Iniciado por:
- writing-plans después de approval
- ralph-mode execution loop
- Usuario invocando con plan adjunto

## COMPORTAMIENTO

### Phase 1: Parse Plan

1. Leer plan completo
2. Identificar tasks y orden
3. Verificar cada task tiene comando de verificación
4. Estimar tiempo total

### Phase 2: Execute Tasks

Para cada task en orden:
1. **Execute** — Aplicar cambios necesarios
2. **Verify** — Ejecutar comando de verificación
3. **Commit** — Si verify pasa, commit atómico
4. **Log** — Registrar en execution log

### Atomic Commits

Cada commit debe ser:
- Self-contained: resuelve un task específico
- Verifiable: pasa su test/verification
- Described: mensaje claro del qué y por qué

### Execution Log Format

```markdown
# Execution Log: [Plan Name]
Started: [timestamp]

## Task 1: [name]
- Command: [what executed]
- Verify: [verification command]
- Result: PASS/FAIL
- Commit: [hash or "none"]

## Task 2: [name]
...

Completed: [timestamp]
Total: [N] tasks, [M] passed, [K] failed
```

### Error Handling

| Situation | Action |
|-----------|--------|
| Task fails verify | Rollback changes, log error, continue |
| Unexpected error | Stop and report immediately |
| Test suite failure | Run individual tests to isolate |

### Progress Reporting

Reportar cada 25% de tasks completadas:
```
[AUTONOMOUS] 2/8 tasks complete — committing [files]
[AUTONOMOUS] 4/8 tasks complete — [description]
...
```

## INTEGRATION

Llama a:
- verification skill después de cada task
- git-worktrees si isolation necesario
- systematic-debugging si errores inesperados

## OUTPUT

- Commits hechos con mensajes descriptivos
- Execution log completo
- Reporte final al usuario
