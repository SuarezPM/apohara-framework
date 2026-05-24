---
name: verification
description: Use when about to claim work is complete, fixed, or passing — before any PR or merge — requires running verification commands and confirming output before asserting success.
---

# VERIFICATION SKILL

## TRIGGER
Antes de declarar trabajo como completo. About to claim "done", "finished", "complete". **Siempre ejecutar antes de PR o merge.**

## COMPORTAMIENTO

### Evidence Before Assertions

**REGLA**: No claim sin evidencia. No "funciona" sin test. No "completo" sin verification.

### Verification Protocol

**Step 1: Run Commands**

Para cada claim, ejecutar comando verificable:

| Claim | Verification Command |
|-------|---------------------|
| Tests pasan | `npm test` / `cargo test` / etc |
| Lint pasa | `npm run lint` / `cargo clippy` |
| Build exitoso | `npm run build` / `cargo build` |
| Docs actualizados | `ls docs/` + review |
| No regressions | `git diff main` review |

**Step 2: Read Output**

- Capturar output de cada comando
- Verificar exit codes
- Documentar cualquier warning

**Step 3: Then Claim**

Solo después de evidencia:
- Tests pasan → "Tests passing"
- Build exitoso → "Build verified"
- Todos checks pasan → "Ready for PR"

### Verification Report

```markdown
# Verification Report: [Feature Name]

## Verification Commands Executed

### Test Suite
Command: `npm test`
Result: PASS
Output: [relevant snippet]

### Build
Command: `npm run build`
Result: PASS
Output: [relevant snippet]

### Lint
Command: `npm run lint`
Result: PASS
Output: [relevant snippet]

## Claims Verified
- [x] Tests passing
- [x] Build successful
- [x] Lint clean
- [x] No console errors

## Claims NOT Verified
- [ ] [any pending items]

## Final Status
VERIFIED / NOT READY
```

### Common Verification Commands

```bash
# JavaScript/TypeScript
npm test
npm run lint
npm run build

# Rust
cargo test
cargo clippy
cargo build --release

# Python
pytest
ruff check .
mypy .

# Go
go test ./...
go vet ./...
go build ./...
```

## FAILURE PROTOCOL

Si verification falla:
1. **No claim "done"**
2. **Document what failed**
3. **Fix mínimo necesario**
4. **Re-verify**

## OUTPUT

- Verification report con evidencia
- Status claro: VERIFIED o NOT READY
- Si NOT READY: list de items pendientes
