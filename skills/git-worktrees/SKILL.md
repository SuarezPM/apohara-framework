---
name: git-worktrees
description: Use when you need to work on multiple features simultaneously or isolate experimental/feature work from the current workspace.
---

# GIT-WORKTREES SKILL

## TRIGGER
Cuando necesitas:
- Trabajar en múltiples features simultáneamente
- Aislar trabajo experimental
- Preparar PRs desde branches separados
- Mantener main/master limpio

## COMPORTAMIENTO

### Create Worktree

```bash
# Desde repo root
git worktree add ../feature-xyz feature-branch
# o desde branch existente
git worktree add ../hotfix-123 main
```

### Setup New Worktree

1. **Create** — `git worktree add [path] [branch]`
2. **Checkout** — Entrar y verificar branch correcto
3. **Dependencies** — Instalar dependencias fresh
4. **Baseline** — Ejecutar tests en clean state
5. **Verify** — Confirmar baseline pasa

### Worktree Inventory

Mantener tracking de todos los worktrees:

```markdown
# Worktrees

| Path | Branch | Purpose | Status |
|------|--------|---------|--------|
| ./main | main | Integration | Active |
| ./feature-auth | feature/auth | Auth rewrite | Active |
| ./hotfix-login | hotfix/login-bug | Login fix | Active |

Total: 3 worktrees
```

### Verification Commands

```bash
# Listar todos los worktrees
git worktree list

# Ver estado del worktree actual
git status
git branch -v

# Verificar baseline
npm test  # o equivalente
```

### Cleanup

Cuando feature está completa:
1. Merge o PR hecho
2. Worktree removido: `git worktree remove [path]`
3. Branch eliminado (si aplica): `git branch -d [branch]`
4. Inventory actualizado

### Provenance Tracking

En cada commit hecho en worktree, mensaje incluye:

```
[worktree: feature-xyz]
- Descripción del cambio
- Referencia a spec si existe
```

## INTEGRATION

- finishing-branch para cleanup
- autonomous-execution para work dentro worktree

## ERROR HANDLING

| Situation | Action |
|-----------|--------|
| Worktree path exists | Choose different path or remove old |
| Branch doesn't exist | Create with `git worktree add -b` |
| Unmerged changes | Force remove with `-f` flag (only if safe) |
| Detached HEAD | Checkout branch before work |

## OUTPUT

- Worktree creado y verificado
- Baseline passes
- Inventory actualizado
- Instrucciones de cleanup al final
