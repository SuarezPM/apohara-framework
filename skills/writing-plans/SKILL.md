---
name: writing-plans
description: Use when a design or spec is approved and a multi-step task needs an implementation plan, before touching code.
---

# WRITING-PLANS — Etapa 2 del pipeline APOHARA

## Overview
Convierte una spec aprobada en un **plan de checkboxes** que el binario de APOHARA ejecuta. El plan es el
**contrato que RALPH corre AFK** — su formato lo dicta el motor, no es prosa para humanos.

## El formato lo dicta el motor
`apohara ralph start <plan.md>` extrae las líneas **`- [ ]`** como tareas a `.apohara/ralph-state.json`.
Por eso:
- Cada tarea = una línea checkbox **`- [ ]`**, atómica, 2-5 min.
- Cada tarea trae su **comando de verificación** (RALPH/`autonomous-execution` verifica antes de `apohara ralph done`).
- **Sin placeholders**: cada tarea es ejecutable y verificable sola (la lee un agente sin tu contexto).

## Estructura
```markdown
# Plan: <Feature>  (spec: docs/superpowers/specs/<...>.md)

## Goal / Architecture / Tech stack

## Tasks
- [ ] T1: <qué hacer, archivo exacto> — verify: `<comando>`
- [ ] T2: <...> — verify: `<comando>`

## Verificación final
`cargo test` · `cargo clippy` · smoke del binario
```

## Self-review (antes de ejecutar)
- [ ] Cada `- [ ]` es atómica y tiene comando de verificación
- [ ] Sin ambigüedades ni placeholders ("hacer algo con X")
- [ ] El orden refleja dependencias reales
- [ ] Cobertura del spec: cada requisito → al menos una tarea

## Ejecución
Tras aprobar el plan → **REQUIRED SUB-SKILL:** `autonomous-execution` (loop execute→verify→commit), o
`apohara ralph start <plan>` para correrlo AFK con el gate `stop`.
Los ejecutores de APOHARA son el agente **`implementer`** (una tarea aislada) o **`ralph`** (el plan
entero, AFK) — ver `subagent-dispatch`.

## Output
Plan en `docs/superpowers/plans/YYYY-MM-DD-<feature>.md`, listo para `apohara ralph start`.
