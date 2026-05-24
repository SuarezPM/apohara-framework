---
name: code-review
description: Use when implementation is complete, before merge or final commit, or when the user explicitly requests a code review.
---

# CODE-REVIEW

## Overview

Revisar el código **contra el plan y los requisitos**, en dos etapas (primero cumplimiento del spec,
después calidad), reportando hallazgos con **severidad** y evidencia (`archivo:línea`).

## Integración APOHARA
- Comando: **`/review`** activa este skill.
- Delegación: el agente **`reviewer`** hace la revisión en contexto aislado (ver `subagent-dispatch`).
- Seguridad: para un pase de seguridad dedicado usá el skill/`security-review` del entorno.

## Dos etapas
1. **Spec compliance:** ¿hace lo que el plan/requisito pedía? ¿algo de más (scope creep) o de menos?
2. **Code quality:** correctitud, edge cases, manejo de errores, tests, naming, duplicación.

## Severidad

| Nivel | Qué es | Acción |
|-------|--------|--------|
| 🔴 Blocker | bug de correctitud, security hole, rompe tests | arreglar antes de merge |
| 🟠 Major | edge case sin cubrir, error handling faltante | arreglar o justificar |
| 🟡 Minor | naming, duplicación, claridad | a criterio |
| ⚪ Nit | estilo/cosmético | opcional |

## Checklist
- [ ] Hace lo del plan (sin scope creep)
- [ ] Correctitud + edge cases
- [ ] Tests cubren lo nuevo y pasan (ver `verification`)
- [ ] Sin secrets hardcodeados
- [ ] Diff mínimo y enfocado

## Reglas
- Cada hallazgo con **evidencia** (`archivo:línea`) y severidad — no "se ve mal" a secas.
- Distinguir blocker de nit; no ahogar lo importante en cosmética.
- Si recibís review → **REQUIRED SUB-SKILL:** `receiving-code-review` (verificar, no acatar a ciegas).
