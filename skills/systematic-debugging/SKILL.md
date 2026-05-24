---
name: systematic-debugging
description: Use when encountering any bug, test failure, or unexpected behavior, before proposing fixes.
---

# SYSTEMATIC-DEBUGGING SKILL

## TRIGGER
Cuando ocurre cualquier:
- Bug reportado
- Test fallando
- Comportamiento inesperado
- Error en runtime o compilación

**REGLA DE ORO**: NO HAY FIXES SIN ROOT CAUSE INVESTIGATION PRIMERO.

## COMPORTAMIENTO

### Phase 1: Root Cause Investigation

**Paso 1: Reproducir**
- Obtener steps exactos para reproducir
- Crear minimal reproduction case
- Confirmar bug existe

**Paso 2: Gather Evidence**
- Stack trace completo
- Logs relevantes
- Estado de variables/ambiente
- Versiones involucradas

**Paso 3: Identify Source**
- ¿Dónde ocurre el error?
- ¿Cuál es el código exacto que falla?
- ¿Por qué falla ahí?

### Phase 2: Pattern Analysis

- ¿Es el primer occurrence o es recurrente?
- ¿Hay similaridades con bugs anteriores?
- ¿El bug es nuevo o existed before?

### Phase 3: Hypothesis

Formular hipótesis:
1. [ ] Hipótesis 1: [explanation]
2. [ ] Hipótesis 2: [explanation]
3. [ ] Hipótesis 3: [explanation]

### Phase 4: Implementation

Solo después de root cause confirmado:

```markdown
# Fix: [Bug Description]

## Root Cause
[Exact cause identified]

## Fix
[What changed and why]

## Verification
[Command to verify fix works]
```

### Debug Log Format

```markdown
# Debug Session: [Bug/Issue]

## Initial Report
[What was reported]

## Steps to Reproduce
1. [step 1]
2. [step 2]

## Evidence Gathered
\`\`\`
[paste relevant logs, traces, state]
\`\`\`

## Root Cause Identified
[ONE SENTENCE: exact cause]

## Hypothesis Tested
- [x] Hypothesis 1: [result]
- [x] Hypothesis 2: [result]

## Fix Applied
[file:line change]

## Verification
[test results before/after]
```

## VERIFICATION CHECKLIST

- [ ] Bug reproducible
- [ ] Root cause identified (not symptom)
- [ ] Fix targets cause, not symptom
- [ ] Test passes after fix
- [ ] No regressions introduced

## COMMON PATTERNS

| Symptom | Check First |
|---------|-------------|
| Null pointer | Initialization order |
| Race condition | Async/await usage |
| Memory leak | Cleanup/dispose calls |
| Performance | N+1 queries, missing indexes |
| Intermittent | State not reset between runs |

## OUTPUT

- Root cause documentado
- Fix implementado
- Verification pasada
- Debug log archivado
