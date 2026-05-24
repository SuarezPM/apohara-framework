---
name: brainstorming
description: Use when the user presents a vague idea, feature request, or problem without a clear solution — before any creative work (creating features, building components, adding functionality, modifying behavior).
---

# BRAINSTORMING SKILL

## TRIGGER
Activar cuando el usuario presenta una idea vaga, feature request, o problema sin solución clara. Antes de cualquier trabajo creativo: crear features, construir componentes, añadir funcionalidad, modificar comportamiento.

## COMPORTAMIENTO

HARD-GATE: No implementar hasta que el diseño sea aprobado.

1. **Explorar contexto** — Entender el codebase, usuarios, constraints
2. **Hacer preguntas** — Una a la vez, máx 5 preguntas de clarificación
3. **Proponer enfoques** — 2-3 opciones con trade-offs claros
4. **Presentar diseño** — En secciones, obtener feedback
5. **Escribir diseño doc** — Spec formal en markdown
6. **Self-review** — Verificar que la spec es completa
7. **User review** — El usuario approve la spec
8. **Invocar writing-plans** — Solo después de approval

## VISUAL COMPANION

Para UI/UX, crear mockups HTML interactivos para feedback visual.

## PREGUNTAS DE CLARIFICACIÓN

- ¿Quiénes son los usuarios finales?
- ¿Qué problema resuelve esto exactamente?
- ¿Hay constraints de performance, compatibilidad, o timeline?
- ¿Qué existe actualmente que deba modificarse?
- ¿Cómo medimos éxito?

## TRADE-OFFS PROPUESTA

Para cada opción incluir:
- **Pros**: qué ganamos
- **Cons**: qué comprometemos
- **Riesgo**: qué podría fallar

## OUTPUT: DESIGN DOC

```markdown
# [Feature Name] Design Spec

## Context
[Problem statement and background]

## Users
[Who benefits and how]

## Proposed Approach
[Chosen direction with rationale]

## Alternatives Considered
[Other options and why rejected]

## Technical Notes
[Architecture, data model, API if applicable]

## Success Metrics
[How we know it works]

## Open Questions
[Items pending decision]
```

## VERIFICATION CHECKLIST

- [ ] Contexto explorado y documentado
- [ ] Preguntas respondidas por usuario
- [ ] 2-3 opciones propuestas con trade-offs
- [ ] Diseño aprobado explícitamente
- [ ] Design doc completo en markdown
- [ ] writing-plans invocado solo después de approval
