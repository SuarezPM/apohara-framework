#!/usr/bin/env node
/**
 * APOHARA HUD - Statusline Display for Claude Code
 * Shows contextual status with visual bars and ANSI colors
 */

import { readFileSync } from 'fs';
import { join } from 'path';

const FRAMEWORK_DIR = process.env.APOHARA_DIR || '/home/thelinconx/apohara-framework';
const STATE_FILE = join(FRAMEWORK_DIR, '.apohara', 'state.json');
const CONTEXT_BAR_LEN = 8;

function loadState() {
  try {
    return JSON.parse(readFileSync(STATE_FILE, 'utf8'));
  } catch {
    return null;
  }
}

function getContextBar(used, limit) {
  const pct = Math.min((used / limit) * 100, 100);
  const filled = Math.round((pct / 100) * CONTEXT_BAR_LEN);
  const empty = CONTEXT_BAR_LEN - filled;

  if (pct < 60) return `[${'\u2588'.repeat(filled)}${'\u2591'.repeat(empty)}]`;
  if (pct < 85) return `[${'\u2588'.repeat(filled)}${'\u2591'.repeat(empty)}]`;
  return `[${'\u2588'.repeat(filled)}${'\u2591'.repeat(empty)}]`;
}

function formatTokens(n) {
  if (n >= 1000000) return `${(n / 1000000).toFixed(1)}M`;
  if (n >= 1000) return `${(n / 1000).toFixed(0)}K`;
  return n.toString();
}

function formatCost(c) {
  return `$${c.toFixed(2)}`;
}

function colorByContext(pct) {
  if (pct < 60) return '\x1b[32m'; // green
  if (pct < 85) return '\x1b[33m'; // yellow
  return '\x1b[31m'; // red
}

function buildHUD(state) {
  if (!state) {
    return '[APOHARA] no state';
  }

  const { repo, branch, contextUsed, contextLimit, tokensUsed, cost, ralphProgress, activeAgents, todosComplete, todosTotal } = state;
  const contextPct = Math.round((contextUsed / contextLimit) * 100);
  const contextBar = getContextBar(contextUsed, contextLimit);
  const color = colorByContext(contextPct);
  const reset = '\x1b[0m';

  const parts = [
    `[APOHARA]`,
    `repo:${repo || 'unknown'}`,
    `branch:${branch || 'unknown'}`,
    `|`,
    `ralph:${ralphProgress || '0/10'}`,
    `|`,
    `ctx:${color}${contextBar}${reset}${contextPct}%`,
    `|`,
    `tokens:${formatTokens(tokensUsed || 0)}`,
    `|`,
    `agents:${activeAgents || 0}`,
    `|`,
    `todos:${todosComplete || 0}/${todosTotal || 0}`,
    `|`,
    `$${cost?.toFixed(2) || '0.00'}`
  ];

  return parts.join(' ');
}

const state = loadState();
console.log(buildHUD(state));