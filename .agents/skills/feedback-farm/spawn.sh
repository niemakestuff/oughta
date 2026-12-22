#!/usr/bin/env bash
# Starts an isolated feedback-farm agent: a headless Claude Code session in FOLDER that loads no
# CLAUDE.md, memory, user settings, hooks, skills or connectors, can't start subagents, and edits
# files only inside FOLDER (edits elsewhere ask, and nobody answers, so they're refused).
#
# Usage: bash .agents/skills/feedback-farm/spawn.sh FOLDER MODEL PROMPT            # new session
#        bash .agents/skills/feedback-farm/spawn.sh FOLDER MODEL PROMPT SESSION    # continue it
#
# Prints the session's JSON result (its session_id is what SESSION takes).
set -euo pipefail

folder=$1
model=$2
prompt=$3
session=${4:-}

claude_bin=$(command -v claude || true)
if [ -z "$claude_bin" ]; then
    claude_bin="$LOCALAPPDATA/Zed/external_agents/registry/npx/claude-acp/node_modules/@anthropic-ai/claude-agent-sdk-win32-x64/claude.exe"
fi

resume=()
if [ -n "$session" ]; then
    resume=(--resume "$session")
fi

cd "$folder"
export CLAUDE_CODE_DISABLE_CLAUDE_MDS=1 CLAUDE_CODE_DISABLE_AUTO_MEMORY=1 ENABLE_CLAUDEAI_MCP_SERVERS=false
exec "$claude_bin" -p "$prompt" "${resume[@]}" --model "$model" --output-format json \
    --setting-sources project --strict-mcp-config --mcp-config '{"mcpServers":{}}' \
    --permission-mode acceptEdits \
    --allowedTools "Bash,PowerShell,Read,Glob,Grep,WebFetch,WebSearch" \
    --disallowedTools "Agent,Workflow,Skill,RemoteTrigger,PushNotification,SendMessage,ListAgents,ScheduleWakeup,CronCreate,CronDelete,CronList" \
    </dev/null
