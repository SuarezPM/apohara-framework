---
name: code-review
description: Use when implementation is complete, before merge or final commit, or when the user explicitly requests a code review.
---

# CODE-REVIEW SKILL

## TRIGGER
Después de implementación completa, antes de merge o commit final. También cuando el usuario solicita revisión explícita.

## COMPORTAMIENTO

### Review Sequence

**Phase 1: Spec Compliance**
Verificar que la implementación matchea la spec aprobada.

- [ ] Cada feature en spec está implementada
- [ ] Cada acceptance criteria se cumple
- [ ] No hay funcionalidad extra no especificada
- [ ] Comportamiento matchea diseño doc

**Phase 2: Code Quality**

- [ ] Código es legible y documentado
- [ ] Nombres descriptivos
- [ ] No hay code smells obvios
- [ ] DRY donde aplica

**Phase 3: Technical Correctness**

- [ ] No hay errores de sintaxis
- [ ] Imports correctos
- [ ] Tipos consistentes
- [ ] Edge cases manejados

**Phase 4: Security & Performance**

- [ ] No hardcoded secrets
- [ ] Validación de input
- [ ] No N+1 queries (si aplica)
- [ ] Recursos limpiados

### Severity Rating

| Severity | Meaning | Action Required |
|----------|---------|-----------------|
| BLOCKER | No merge | Must fix before approval |
| MAJOR | Should fix | Request changes |
| MINOR | Nice to fix | Suggest only |
| PRAISE | Exceptionally good | Highlight |

### Feedback Format

```markdown
## [BLOCKER] Description

**File**: `path/to/file.js:line`
**Issue**: [what's wrong]
**Impact**: [why it matters]
**Fix**: [suggestion]

## [MINOR] Description
...
```

### Review Report

```markdown
# Code Review: [Feature Name]

## Summary
[Overall assessment]

## Spec Compliance
PASS / FAIL — [details]

## Issues Found

### Blockers
- [list]

### Major
- [list]

### Minor
- [list]

## Praises
- [list of good things]

## Recommendation
APPROVED / CHANGES REQUESTED / REJECTED
```

## VERIFICATION

- [ ] Todos los tests pasan
- [ ] Lint/format checks pasan
- [ ] Coverage no ha disminuido

## OUTPUT

Review completo con:
- Issues categorizados por severity
- Sugerencias de fix específicas
- Recommendation clara
