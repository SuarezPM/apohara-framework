---
name: finishing-branch
description: Use when implementation is complete and tests pass, and you need to decide how to integrate the work (merge back, open a PR, or clean up).
---

# FINISHING-BRANCH — Etapa final del pipeline APOHARA

## Overview
Etapa terminal de la pipeline: brainstorm → plan → RALPH → **finish**. Cuando la implementación está
completa (o RALPH marcó COMPLETE), decidir cómo integrar el trabajo.

## 1. Verificar PRIMERO (evidencia, no confianza)
**REQUIRED SUB-SKILL:** `verification`. En este repo, mínimo:
- `cargo test` → verde
- `cargo clippy` → sin warnings nuevos
- smoke del binario (`./target/release/apohara version`)
- Si venís de RALPH: `apohara ralph status` debe mostrar **0 pendientes** (las `block`eadas se resuelven o quedan documentadas como decisión del usuario).

No declarar "listo para mergear" sin estos comandos corridos y leídos.

## 2. Opciones de integración
| Situación | Recomendado |
|-----------|-------------|
| Fix chico, necesidad inmediata | merge local |
| Necesita review | PR (`gh pr create`) |
| Desarrollo en curso | mantener branch |
| Experimento abandonado | discard |

```bash
# Merge local
git checkout main && git pull && git merge <branch> && git push
# PR
git push -u origin <branch> && gh pr create
# Discard (IRREVERSIBLE → confirmar explícito)
git branch -D <branch>
```

## 3. Cleanup de worktree
Si hubo worktree (ver `git-worktrees`): `git worktree remove <path>` **desde la raíz del repo** (no desde
adentro), y solo los que creaste para esto.

## Regla
- Verificar (§1) antes de cualquier claim de "done".
- **Discard es destructivo / irreversible** → confirmación humana explícita (regla de reversibilidad de `ralph-mode`); RALPH nunca descarta un branch solo.
