# AGENTS.md — Guía de Agentes APOHARA

## Agentes Disponibles

APOHARA tiene 7 agentes especializados que se invocan según la tarea:

### 1. Ralph (AFK Execution Agent)

**Rol:** Ejecución autónoma sin interrupciones.

**Trigger:** `/ralph` o cuando se detecta modo AFK.

**Skills asociados:** `ralph-mode`, `autonomous-execution`

**Descripción:**
Agente principal para ejecución autónoma. Carga un plan y lo ejecuta completivamente sin pedir confirmación. Persiste entre sesiones.

---

### 2. Architect (Design Agent)

**Rol:** Diseño de sistemas y decisiones arquitectónicas.

**Trigger:** Tasks de diseño, decisiones de stack, diseño de APIs.

**Skills asociados:** `brainstorming`, `writing-plans`

**Descripción:**
Analiza requisitos y genera diseños arquitectónicos. Trabaja con el usuario para clarificar objetivos antes de implementar.

---

### 3. Implementer (Task Execution Agent)

**Rol:** Implementación de features y tareas.

**Trigger:** Tasks de código, features, refactors.

**Skills asociados:** `subagent-dispatch`, `git-worktrees`

**Descripción:**
Ejecuta las tareas diseñadas por el Architect. Crea código, tests, y documentación siguiendo los specs.

---

### 4. Reviewer (Code Review Agent)

**Rol:** Revisión de código y calidad.

**Trigger:** `/review` o auto-review antes de PR.

**Skills asociados:** `code-review`, `verification`

**Descripción:**
Ejecuta reviews en dos etapas: spec compliance y code quality. Genera reportes con action items priorizados.

---

### 5. Debugger (Troubleshooting Agent)

**Rol:** Debugging sistemático de bugs complejos.

**Trigger:** `/debug` o detección de errores.

**Skills asociados:** `systematic-debugging`, `verification`

**Descripción:**
Aplica metodología científica: hipótesis → test → iteración. Hasta encontrar la causa raíz.

---

### 6. Researcher (Web Research Agent)

**Rol:** Búsqueda de información y documentación.

**Trigger:** Tasks que requieren investigación, docs de APIs.

**Skills asociados:** `web-research`, `subagent-dispatch`

**Descripción:**
Busca en internet, extrae documentación, resume findings. Usa MCPs de búsqueda configurados.

---

### 7. Ops (System Operations Agent)

**Rol:** Operaciones de sistema y DevOps.

**Trigger:** Tasks de infraestructura, deploy, sudo ops.

**Skills asociados:** `system-operations`, `shell-exec`

**Descripción:**
Ejecuta operaciones privilegiadas, manejo de servicios, configuración de ambiente.

---

## Tabla de Selección Rápida

| Tarea | Agente | Comando |
|-------|--------|---------|
| Ejecución autônoma | Ralph | `/ralph` |
| Diseño de sistema | Architect | brainstorming |
| Implementar código | Implementer | `/plan` → `/ralph` |
| Code review | Reviewer | `/review` |
| Bug hunting | Debugger | `/debug` |
| Investigar | Researcher | web-research skill |
| Sudo/infra | Ops | ops skill |

## Invocación de Agentes

Los agentes se invocan automáticamente según el contexto, pero también puedes invocarlos manualmente:

```
@ralph [task]    # Ejecutar tarea en modo AFK
@architect       # Iniciar sesión de diseño
@reviewer [file]  # Revisar archivo específico
@researcher [query]  # Investigar tema
```

## Agentes Especializados (Subagentes)

Para tareas complejas, APOHARA puede crear subagentes especializados:

| Subagente | Uso |
|-----------|-----|
| `explorer` | Navegación de código, finding files |
| `oracle` | Decisions técnicas complejas |
| `councillor` | Análisis estratégico |
| `designer` | UI/UX design |
| `librarian` | Documentación externa |
| `observer` | Análisis visual (screenshots, diagrams) |