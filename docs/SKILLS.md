# SKILLS.md — Guía de Skills APOHARA

> Skills slim: máximo 200 líneas por SKILL.md

## Sistema de Skills

Los skills se auto-disparan según el contexto de la conversación. También puedes invocarlos manualmente con `/skill [nombre]`.

## Lista de Skills

### 1. brainstorming

**Trigger:** Inicio de proyecto, decisiones de diseño, requisitos vagos.

**Uso:**
```
/skill brainstorming
[brainstorming en modo interactivo]
```

**Descripción:**
Genera claridad sobre objetivos, constraints, y scope. Pregunta澄清 issues y documenta el contexto del problema.

---

### 2. writing-plans

**Trigger:** `/plan`, después de brainstorming.

**Uso:**
```
/skill writing-plans
```

**Descripción:**
Genera plan estructurado en `.plans/`. Incluye objetivos, tareas, dependencias, y criterios de verificación.

---

### 3. ralph-mode

**Trigger:** `/ralph`, modo AFK.

**Uso:**
```
/ralph [plan-file]
/ralph --status
```

**Descripción:**
Activa ejecución autónoma. Lee plan, ejecuta tareas secuencialmente, persiste estado entre sesiones.

---

### 4. autonomous-execution

**Trigger:** Dentro de RALPH mode.

**Uso:**
Automático, invocado por ralph-mode.

**Descripción:**
Gestiona la ejecución de tareas sin intervención. Maneja errores, reintentos, y reporting.

---

### 5. web-research

**Trigger:** Necesidad de docs, APIs, información externa.

**Uso:**
```
@researcher [pregunta]
/skill web-research
```

**Descripción:**
Busca en internet usando brave-search y tavily. Resume findings y proporciona links.

---

### 6. system-operations

**Trigger:** Tasks de infra, sudo, systemctl.

**Uso:**
```
@ops [comando]
/skill system-operations
```

**Descripción:**
Ejecuta operaciones de sistema con permisos elevados. Maneja servicios, configuración, logs.

---

### 7. subagent-dispatch

**Trigger:** Tasks que requieren trabajo paralelo.

**Uso:**
```
@orchestrator [task list]
/skill subagent-dispatch
```

**Descripción:**
Lanza subagentes en paralelo para tareas independientes. Coordina resultados y agrega contexto.

---

### 8. code-review

**Trigger:** `/review`.

**Uso:**
```
/review [archivo]
/review --diff HEAD~3..HEAD
```

**Descripción:**
Review estructurado en dos etapas: spec compliance y code quality. Reporte con action items.

---

### 9. git-worktrees

**Trigger:** Features grandes, trabajo paralelo.

**Uso:**
```
apohara worktree create [branch]
apohara worktree list
apohara worktree cleanup [branch]
```

**Descripción:**
Crea y gestiona Git worktrees para trabajo aislado en features grandes.

---

### 10. systematic-debugging

**Trigger:** `/debug`, errores complejos.

**Uso:**
```
/debug [contexto]
/debug --hypothesis [texto]
```

**Descripción:**
Metodología científica para bugs: hipótes → test → iteración → causa raíz.

---

### 11. finishing-branch

**Trigger:** `/done`.

**Uso:**
```
/done
/done --pr [branch]
```

**Descripción:**
Limpia recursos, ejecuta tests, crea PR. Checklist final antes de merge.

---

### 12. verification

**Trigger:** Después de cada fix o implementación.

**Uso:**
Automático después de tasks.

**Descripción:**
Ejecuta tests, verifica criteria del plan, valida que todo funciona.

---

## Tabla de Triggers

| Skill | Auto-trigger | Manual trigger |
|-------|-------------|----------------|
| brainstorming | Inicio proyecto | `/skill brainstorming` |
| writing-plans | Después brainstorm | `/plan` |
| ralph-mode | `/ralph` | `/ralph` |
| autonomous-execution | Inside ralph | Auto |
| web-research | Investigación needed | `@researcher` |
| system-operations | Infra tasks | `@ops` |
| subagent-dispatch | Tasks paralelas | `@orchestrator` |
| code-review | `/review` | `/review` |
| git-worktrees | Features grandes | `apohara worktree` |
| systematic-debugging | `/debug` | `/debug` |
| finishing-branch | `/done` | `/done` |
| verification | Post-fix | Auto |

## Formato de SKILL.md

```markdown
# [skill-name]

## Trigger
[Cuándo se activa]

## Uso
[Comandos/ejemplos]

## Descripción
[Qué hace el skill]

## Proceso
[Pasos del skill]

## Integraciones
[MCPs, agents, otros skills]
```

## Skills Custom

Para crear un skill custom:
```bash
mkdir -p skills/mi-skill/
cat > skills/mi-skill/SKILL.md << 'EOF'
# mi-skill

## Trigger
[cuándo se activa]

## Uso
/skill mi-skill

## Descripción
[qué hace]
EOF
```