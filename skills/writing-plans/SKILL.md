---
name: writing-plans
description: Use when a design or spec is approved and a multi-step task needs an implementation plan, before touching code.
---

# WRITING-PLANS SKILL

## TRIGGER
Después de diseño aprobado, antes de tocar código. Solo invocar después de que brainstorming haya entregado design doc aprobado por usuario.

## COMPORTAMIENTO

### Plan Structure

```markdown
# Plan: [Feature Name]

## Goal
[One sentence: qué logramos]

## Architecture
[Alta-level: componentes, flujos, datos]

## Tech Stack
[Stack exacto a usar]

## Tasks
1. [Task name] — [2-5 min] — [comando/test específico]
2. [Task name] — [2-5 min] — [comando/test específico]
3. ...

## Verification
[Comandos para verificar al final]
```

### Rules

- **Tareas pequeñas**: 2-5 min máximo cada una
- **SIN placeholders**: cada task tiene comando/test ejecutable
- **Atomicidad**: cada task es independently verifiable
- **Orden lógico**: dependencias explícitas

### SELF-REVIEW Checklist

Antes de invocar autonomous-execution:

- [ ] Cada task tiene descripción clara de resultado
- [ ] Cada task tiene comando de verificación
- [ ] No hay ambigüedades ("hacer algo con X")
- [ ] El orden de tasks refleja dependencias reales
- [ ] El plan completo cabe en memoria sin confusion

## INVOCACIÓN

```
@fixer Plan approved. Execute:

[pegar plan completo]
```

## ERROR HANDLING

Si una task falla:
1. Documentar error
2. Fix mínimo para continuar
3. Si no es continuable, parar y reportar

## OUTPUT

Plan executado con:
- Commits por cada task completada
- Log de verification commands ejecutados
- Reporte de errores si los hay
