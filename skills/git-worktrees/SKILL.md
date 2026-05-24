---
name: git-worktrees
description: Use when you need to work on multiple features simultaneously or isolate experimental/feature work from the current workspace.
---

# GIT-WORKTREES — Aislamiento para corridas RALPH / features

## Overview
Aislar trabajo —sobre todo una corrida **RALPH AFK**— en un worktree, para que la ejecución no
supervisada no toque el árbol principal. APOHARA usa **git worktree nativo** (no hay subcomando
`apohara worktree`).

## Cuándo
- **Antes de un `apohara ralph start`** sobre una feature grande → aislás el AFK del main.
- Varias features en paralelo / mantener main limpio / preparar PRs.

## Crear + baseline
```bash
git worktree add ../apohara-feat-x -b feature/x   # branch nuevo, aislado
cd ../apohara-feat-x
cargo build && cargo test                          # baseline en estado limpio ANTES de ejecutar
```
**Confirmá que el baseline pasa antes de soltar RALPH ahí** — si no, RALPH arranca sobre un árbol roto.

## Inventario + cleanup
`git worktree list` para ver los activos. Al terminar → **REQUIRED SUB-SKILL:** `finishing-branch`
(decide merge/PR/discard + `git worktree remove`).

## Errores
| Situación | Acción |
|-----------|--------|
| El path ya existe | otro path, o remover el viejo |
| El branch no existe | `git worktree add -b <branch> <path>` |
| Cambios sin mergear | NO force-remover sin confirmar (irreversible → ver `ralph-mode`) |
| HEAD desacoplado | checkout del branch antes de trabajar |

## Reglas
- Solo limpiar worktrees que **vos** creaste para esto (provenance).
- **No** corras `git worktree remove` desde adentro del worktree — `cd` a la raíz del repo primero.
