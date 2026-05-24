#!/bin/bash
# APOHARA Hook: session-start
# Initializes state and detects git context

APOHARA_DIR="${HOME}/.apohara"
STATE_FILE="${APOHARA_DIR}/state.json"
LOG_FILE="${HOME}/.plans/RALPH-LOG.md"

# Create .apohara directory if not exists
mkdir -p "${APOHARA_DIR}"

# Detect git repo and branch
REPO=$(git rev-parse --show-toplevel 2>/dev/null | xargs basename 2>/dev/null || echo "unknown")
BRANCH=$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo "unknown")

# Initialize state.json if not exists or is invalid
if [ ! -f "${STATE_FILE}" ] || ! jq -e . "${STATE_FILE}" > /dev/null 2>&1; then
  cat > "${STATE_FILE}" << 'EOF'
{
  "repo": "unknown",
  "branch": "unknown",
  "contextUsed": 0,
  "contextLimit": 200000,
  "tokensUsed": 0,
  "cost": 0,
  "ralphProgress": "0/10",
  "activeAgents": 0,
  "todosComplete": 0,
  "todosTotal": 0,
  "toolCalls": 0
}
EOF
fi

# Update repo and branch in state
if command -v jq &> /dev/null; then
  jq --arg repo "${REPO}" --arg branch "${BRANCH}" \
     '.repo = $repo | .branch = $branch' "${STATE_FILE}" > "${STATE_FILE}.tmp" && \
     mv "${STATE_FILE}.tmp" "${STATE_FILE}"
fi

echo "[APOHARA] Session started: ${REPO} (${BRANCH})"