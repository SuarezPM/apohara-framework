---
name: brainstorming
description: Use when the user presents a vague idea, feature request, or problem without a clear solution — before any creative work (creating features, building components, adding functionality, modifying behavior).
---

# BRAINSTORMING — Etapa 1 del pipeline APOHARA

## Overview
Primera etapa de la pipeline de APOHARA: **brainstorm → spec → plan → RALPH (AFK) → finish**.
Convierte una idea vaga en una spec aprobada. **HARD-GATE: no implementar, planear ni scaffoldear hasta
que el diseño esté aprobado** — aplica a TODO proyecto, por simple que parezca.

## Por qué pesa MÁS en APOHARA que en un flujo normal
El plan que sale de acá lo ejecuta **RALPH sin supervisión (AFK)**. Por la regla de reversibilidad de
`ralph-mode`, RALPH **bloquea** toda decisión irreversible que aparezca a mitad de la corrida. Entonces el
objetivo del brainstorming es **resolver acá las decisiones irreversibles/ambiguas** — cada una resuelta
ahora es un blocker menos en la corrida AFK. Brainstorming flojo ⇒ RALPH lleno de blocks o, peor, una
decisión irreversible mal tomada sin nadie mirando.

## Proceso
1. **Explorar contexto** — codebase, constraints, git, lo que ya existe.
2. **Preguntar** — una pregunta a la vez (máx ~5), multiple-choice cuando se pueda.
3. **Proponer 2-3 enfoques** — con pros/cons/riesgo **y reversibilidad**: si una decisión es cara de deshacer, resolvela y fijala ACÁ.
4. **Presentar el diseño por secciones**, aprobar cada una.
5. **Escribir la spec** → `docs/superpowers/specs/YYYY-MM-DD-<topic>-design.md`.
6. **Self-review** — placeholders, contradicciones, ambigüedad, scope.
7. **Review del usuario** sobre el archivo.
8. **Solo tras approval → `writing-plans`** (REQUIRED SUB-SKILL). Nunca antes.

## La spec (output)
`Context · Decisiones (marcando las irreversibles, ya resueltas) · Approach · Alternativas · Notas
técnicas · Criterios de éxito · Fuera de alcance (YAGNI)`.

## Red flags — STOP
- "Es simple, no necesita diseño" → es donde las suposiciones cuestan más (y en AFK no hay quién corrija).
- Empezar a codear/planear sin spec aprobada.
- Dejar una decisión irreversible "para que RALPH decida" → RALPH la va a bloquear; resolvela acá.
