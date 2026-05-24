---
name: verification
description: Use when about to claim work is complete, fixed, or passing — before any PR or merge — requires running verification commands and confirming output before asserting success.
---

# VERIFICATION

## Overview

Evidencia antes de afirmar. **Reportá exactamente qué corriste** — nunca "todo verde" sobre evidencia
parcial. (Tu CLAUDE.md global ya exige correr tests antes de declarar; este skill agrega los **comandos
reales de APOHARA** y los errores de reporte específicos.)

## Comandos de verificación de APOHARA (Rust)

| Qué confirmás | Comando | Verde si |
|---------------|---------|----------|
| Tests | `cargo test` | `test result: ok. N passed; 0 failed` |
| Sin warnings | `cargo clippy 2>&1 \| grep "warning:"` | solo warnings preexistentes conocidos (o ninguno) |
| Build release | `cargo build --release` | `Finished` sin errores |
| Smoke binario | `./target/release/apohara version` | `apohara 1.0.0` |
| Plugin válido | `claude plugin validate .` | `✔ Validation passed` |
| Hook fail-safe | `echo 'no-json' \| ./target/debug/apohara hook pre-tool; echo $?` | `0` (no rompe) |

**Bar del proyecto:** la suite pasa, clippy sin warnings nuevos, release compila.

## Reportá exactamente qué corriste

Estos son los errores de reporte que importan (el "skip total" ya lo evitás):

| Trampa | Correcto |
|--------|----------|
| Correr `cargo build` y decir "tests pasan" | build ≠ tests. Decí "compila; tests no corridos aún". |
| Correr un subset (`cargo test --lib config`) y decir "todo verde" | subset ≠ suite. Decí "config: N ok; suite completa no corrida". |
| Un test flaky falla → declararlo flaky a ojo | re-correr aislado; confirmar, no asumir. |
| "se ve bien" / "estoy seguro" | "se ve bien" ≠ verificado. Corré el comando. |

## Antes de declarar "hecho"

- [ ] Corrí el comando real (no lo asumí)
- [ ] Leí la salida (no solo el exit code)
- [ ] Lo que afirmo = lo que observé (sin extrapolar de un subset)
- [ ] Si es para merge: suite completa + clippy, no solo el módulo tocado
