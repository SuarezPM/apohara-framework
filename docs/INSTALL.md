# INSTALL.md — Guía de Instalación

## Instalación Rápida (Una línea)

```bash
curl -sSL https://raw.githubusercontent.com/apohara/apohara-framework/main/install.sh | bash
```

## Requisitos

- **Sistema:** Ubuntu 20.04+ / Debian 11+ / macOS 12+
- **Rust:** 1.70+ (para compilar desde source)
- **Git:** 2.30+
- **Node.js:** 18+ (para MCP servers)
- **npx:** Disponible

## Pasos de Instalación

### 1. Instalación Automática (Recommended)

```bash
curl -sSL https://raw.githubusercontent.com/apohara/apohara-framework/main/install.sh | bash
```

El instalador:
1. Detecta tu SO y arquitectura
2. Instala dependencias si faltan
3. Descarga el binario pre-compilado O compila desde source
4. Crea estructura de directorios
5. Configura hooks de shell
6. Instala Claude Code plugin (opcional)

### 2. Instalación Manual

```bash
# Clonar repo
git clone https://github.com/apohara/apohara-framework.git ~/.apohara

# Entrar al directorio
cd ~/.apohara

# Compilar (si no hay binario para tu plataforma)
cargo build --release

# Instalar binario
sudo cp target/release/apohara /usr/local/bin/

# Configurar shell
echo 'export APOHARA_HOME="$HOME/.apohara"' >> ~/.bashrc
echo 'source ~/.apohara/apohara.sh' >> ~/.bashrc
```

## Configuración Post-Instalación

### 1. Variables de Entorno

```bash
# En ~/.bashrc o ~/.zshrc
export APOHARA_HOME="$HOME/.apohara"
export APOHARA_HUD=1                    # Activar HUD
export APOHARA_MODE=auto                 # Modo: auto|brainstorming|planning|execution|review
export APOHARA_PLAN_DIR=".plans"         # Directorio de planes

# MCP API Keys (opcional)
export BRAVE_API_KEY=your_key
export TAVILY_API_KEY=your_key
export GITHUB_TOKEN=your_token
```

### 2. Integración Claude Code

```bash
# Copiar CLAUDE.md a tu proyecto
cp ~/.apohara/docs/CLAUDE.md /tu-proyecto/CLAUDE.md

# O agregar a CLAUDE.md existente
cat ~/.apohara/docs/CLAUDE.md >> /tu-proyecto/CLAUDE.md
```

### 3. MCP Servers

```bash
# Instalar MCP servers
apohara mcp install

# O manualmente con npx
npx -y @modelcontextprotocol/server-brave-search
```

## Estructura de Archivos

```
~/.apohara/
├── bin/                    # Binarios (apohara, hooks)
├── config/
│   └── apohara.toml        # Configuración global
├── skills/                 # Skills del framework
├── agents/                 # Definiciones de agentes
├── .plans/                 # Plans de implementación
├── .apohara/
│   ├── state.json          # Estado del HUD
│   └── memory.db           # Memory MCP SQLite
└── logs/
    └── apohara.log         # Logs de ejecución
```

## Verificación de Instalación

```bash
# Verificar que funciona
apohara --version

# Ver estado de MCPs
apohara mcp status

# Test de HUD
apohara hud --test

# Ver skills disponibles
apohara skills list
```

## Desinstalación

```bash
# Parar servicios
apohara stop

# Remover archivos (confirmación requerida)
apohara uninstall --all

# O manual
rm -rf ~/.apohara
rm ~/.bashrc  # Editar y quitar líneas de APOHARA
```

## Troubleshooting de Instalación

### "curl: command not found"

```bash
sudo apt-get install curl
```

### "cargo: command not found"

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### "npx: command not found"

```bash
sudo apt-get install nodejs npm
```

### Permisos denegados en `/usr/local/bin/`

```bash
# Opción 1: Sin sudo (usuario con permisos)
mkdir -p ~/.local/bin
export PATH="$HOME/.local/bin:$PATH"
cp apohara ~/.local/bin/

# Opción 2: Agregar al PATH sin copiar
export PATH="$HOME/.apohara/bin:$PATH"
```

### MCP servers no conectan

```bash
# Ver logs
tail -f ~/.apohara/logs/apohara.log

# Reiniciar MCPs
apohara mcp restart
```

## Docker Installation (Opcional)

```bash
# Build imagen
docker build -t apohara .

# Run interactivo
docker run -it --rm \
  -v $(pwd):/workspace \
  -e APOHARA_HOME=/workspace/.apohara \
  apohara

# Run con GUI (para Claude Code)
docker run -it --rm \
  -v $(pwd):/workspace \
  -v /var/run/docker.sock:/var/run/docker.sock \
  -e APOHARA_HOME=/workspace/.apohara \
  -e DOCKER_HOST=unix:///var/run/docker.sock \
  apohara
```

## Actualización

```bash
# Actualizar binario
apohara update

# O manual
cd ~/.apohara && git pull && cargo build --release
```