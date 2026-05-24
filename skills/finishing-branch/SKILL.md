---
name: finishing-branch
description: Use when implementation is complete and tests pass, and you need to decide how to integrate the work (merge back, open a PR, or clean up).
---

# FINISHING-BRANCH SKILL

## TRIGGER
Cuando:
- Implementación completa
- Tests pasando
- Branch lista para integrar
- Usuario indica que feature está done

## COMPORTAMIENTO

### Pre-Integration Checklist

- [ ] Tests pasan localmente
- [ ] Lint/format checks pasan
- [ ] No merge conflicts
- [ ] Branch sincronizada con base
- [ ] Documentación actualizada

### Integration Options

**Option A: Merge Locally**
```bash
git checkout main
git merge feature-branch
git push
git branch -d feature-branch
```

**Option B: Pull Request**
```bash
git push -u origin feature-branch
# Crear PR via GitHub/CLI
```

**Option C: Keep Branch Alive**
- Mantener branch para futuro desarrollo
- No hacer cleanup de worktrees

**Option D: Discard**
```bash
git checkout main
git branch -D feature-branch
git worktree remove ../feature-branch
```

### Decision Matrix

| Situation | Recommended |
|-----------|-------------|
| Small fix, immediate need | Merge locally |
| Feature needs review | PR |
| Ongoing development | Keep branch |
| Abandoned experiment | Discard |

### Worktree Cleanup

Si hay worktree asociado:
```bash
# Verificar no hay trabajo pendiente
git worktree list

# Remover si completo
git worktree remove ../feature-branch

# Verificar inventory actualizado
git worktree list
```

### Final Report

```markdown
# Branch Completion: [branch-name]

## Summary
[What was done]

## Integration
[merge/pr/discard]

## Commits
- [hash] [message]
- ...

## Worktrees Cleaned
- [list of removed worktrees]

## Next Steps
[Any follow-up needed]
```

## VERIFICATION

- [ ] Main branch actualizado
- [ ] All tests pasar en main
- [ ] No artifactsleft
- [ ] Inventory de worktrees actualizado

## OUTPUT

- Branch integrada o limpia
- Worktrees removidos
- Report final entregado
