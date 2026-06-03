#!/usr/bin/env bash
set -euo pipefail

TEST_HOME="/tmp/zcli-test"
BIN="target/debug/zcli"

rm -rf "$TEST_HOME"

echo "=== Step 1: Fresh install ==="
HOME="$TEST_HOME" "$BIN" install ai-workspace
echo ""

echo "--- Verifying files ---"
test -d "$TEST_HOME/.agents/agents"  || { echo "FAIL: .agents/agents missing"; exit 1; }
test -d "$TEST_HOME/.agents/skills"  || { echo "FAIL: .agents/skills missing"; exit 1; }
test -f "$TEST_HOME/.agents/AGENTS.md" || { echo "FAIL: AGENTS.md missing"; exit 1; }
echo "  ✓ All profile files present"
echo ""

echo "--- Verifying symlinks ---"
readlink "$TEST_HOME/.claude/CLAUDE.md" | grep -q "$TEST_HOME/.agents/AGENTS.md" || { echo "FAIL: CLAUDE.md symlink"; exit 1; }
readlink "$TEST_HOME/.claude/agents"     | grep -q "$TEST_HOME/.agents/agents"     || { echo "FAIL: agents symlink"; exit 1; }
readlink "$TEST_HOME/.claude/skills"     | grep -q "$TEST_HOME/.agents/skills"     || { echo "FAIL: skills symlink"; exit 1; }
readlink "$TEST_HOME/.qwen/memory.md"    | grep -q "$TEST_HOME/.agents/AGENTS.md"  || { echo "FAIL: memory.md symlink"; exit 1; }
readlink "$TEST_HOME/.qwen/agents"       | grep -q "$TEST_HOME/.agents/agents"     || { echo "FAIL: qwen agents symlink"; exit 1; }
readlink "$TEST_HOME/.qwen/skills"       | grep -q "$TEST_HOME/.agents/skills"     || { echo "FAIL: qwen skills symlink"; exit 1; }
echo "  ✓ All 6 symlinks correct"
echo ""

echo "=== Step 2: Idempotent re-run (should warn/skip) ==="
HOME="$TEST_HOME" "$BIN" install ai-workspace
echo ""

echo "=== Step 3: Force re-run (should overwrite) ==="
HOME="$TEST_HOME" "$BIN" install ai-workspace --force
echo ""

echo "=== Cleanup ==="
rm -rf "$TEST_HOME"
echo "  ✓ Test sandbox removed"
echo ""
echo "All tests passed."
