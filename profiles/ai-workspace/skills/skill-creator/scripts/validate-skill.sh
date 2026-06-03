#!/bin/bash

validate_skill() {
    local skill_name="$1"
    local skill_path="$HOME/.agents/skills/$skill_name"
    local errors=0
    local warnings=0

    echo "Validating skill: $skill_name"
    echo "================================"

    # Check directory exists
    if [ ! -d "$skill_path" ]; then
        echo "❌ Skill directory does not exist: $skill_path"
        return 1
    fi
    echo "✅ Directory exists: $skill_path"

    # Check SKILL.md exists
    if [ ! -f "$skill_path/SKILL.md" ]; then
        echo "❌ SKILL.md not found"
        ((errors++))
    else
        echo "✅ SKILL.md exists"
    fi

    # Check YAML frontmatter
    if ! grep -q "^name:" "$skill_path/SKILL.md" 2>/dev/null; then
        echo "❌ Missing 'name:' field"
        ((errors++))
    else
        echo "✅ Has 'name:' field"
    fi

    if ! grep -q "^description:" "$skill_path/SKILL.md" 2>/dev/null; then
        echo "❌ Missing 'description:' field"
        ((errors++))
    else
        echo "✅ Has 'description:' field"
    fi

    if ! grep -q "^version:" "$skill_path/SKILL.md" 2>/dev/null; then
        echo "❌ Missing 'version:' field"
        ((errors++))
    else
        echo "✅ Has 'version:' field"
    fi

    # Check description format
    if grep "^description:" "$skill_path/SKILL.md" 2>/dev/null | grep -q "This skill should be used when"; then
        echo "✅ Description uses third-person format"
    else
        echo "⚠️  Description doesn't use third-person format (should start with 'This skill should be used when')"
        ((warnings++))
    fi

    # Check word count
    local word_count=$(wc -w < "$skill_path/SKILL.md" 2>/dev/null | tr -d ' ')
    if [ -z "$word_count" ]; then
        echo "❌ Could not count words"
        ((errors++))
    elif [ "$word_count" -gt 5000 ]; then
        echo "⚠️  SKILL.md is large ($word_count words). Consider moving content to references/"
        ((warnings++))
    else
        echo "✅ Word count is reasonable ($word_count words)"
    fi

    # Check for key sections
    for section in "What This Skill Does" "When to Use"; do
        if ! grep -q "$section" "$skill_path/SKILL.md" 2>/dev/null; then
            echo "⚠️  Missing recommended section: $section"
            ((warnings++))
        fi
    done

    # Check for optional directories
    if [ -d "$skill_path/scripts" ]; then
        echo "✅ Has scripts/ directory"
    fi
    if [ -d "$skill_path/references" ]; then
        echo "✅ Has references/ directory"
    fi
    if [ -d "$skill_path/assets" ]; then
        echo "✅ Has assets/ directory"
    fi

    echo "================================"
    echo "Validation complete:"
    echo "  Errors: $errors"
    echo "  Warnings: $warnings"

    if [ $errors -eq 0 ]; then
        echo "✅ Validation passed!"
        return 0
    else
        echo "❌ Validation failed with $errors error(s)"
        return 1
    fi
}

# Show usage if no argument
if [ -z "$1" ]; then
    echo "Usage: validate-skill.sh <skill-name>"
    echo ""
    echo "Example:"
    echo "  validate-skill.sh skill-creator"
    echo ""
    echo "Available skills:"
    ls -1 ~/.agents/skills/ 2>/dev/null | grep -v "validate-skill.sh" | sed 's/^/  /'
    exit 1
fi

# Run validation
validate_skill "$1"
