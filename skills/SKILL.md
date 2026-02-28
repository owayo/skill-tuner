---
name: skill-tuner
description: |
  skill-tuner is an installed CLI tool (`skill-tuner`) for evaluating and tuning Claude Code skill trigger accuracy.
  Use this skill whenever the user wants to review, test, or improve a Claude Code skill's eval set.

  ALWAYS use this skill when the user asks:
  - "eval set をレビューしたい" / "eval set を確認して" / "eval review"
  - "スキルのトリガーをテストしたい" / "skill trigger test"
  - "skill-tuner" / "スキルチューナー"
  - "スキルの評価" / "skill evaluation" / "eval set を作って"
  - "スキル一覧" / "list skills" / "インストール済みスキル"
  - "スキルのバリデーション" / "validate skill"
  - "skill-tune して" / "スキルをチューニング" / "bench"

  This skill provides the workflow for generating eval queries, benchmarking trigger accuracy, and running skill-tuner commands.
---

# skill-tuner

Claude Code スキルの品質を評価・改善するための CLI ツール。

## Available Commands

```bash
skill-tuner list                                                      # List installed skills
skill-tuner validate --skill <path>                                   # Validate skill structure
skill-tuner review --skill <path> --evals <json> [--open]             # Generate review HTML
skill-tuner bench --skill <path> --results <json> [--open]            # Generate bench report
```

## Workflow: Eval Set Review

When the user wants to review a skill's eval set, follow these steps:

### Step 1: Read the target skill's SKILL.md

```bash
cat <skill_dir>/SKILL.md
```

Read the full SKILL.md to understand:
- The skill's name and description
- Trigger phrases listed in the description
- What the skill does (body content)
- What tools/commands it provides

### Step 2: Generate eval queries

Based on the SKILL.md content, generate **20 eval queries** as a JSON file:
- **10 should_trigger=true**: Realistic queries that SHOULD trigger the skill
- **10 should_trigger=false**: Realistic queries that should NOT trigger the skill

**Rules for should_trigger=true queries:**
- Write as a real developer would actually type in a Claude Code session
- Mix Japanese and English naturally
- Include concrete file paths, function names, variable names
- Vary tone: casual ("〜してほしい"), polite, direct ("show me...")
- Cover all major use cases from the skill's description
- Include edge cases at the boundary of the skill's scope

**Rules for should_trigger=false queries:**
- Plausible developer requests OUTSIDE the skill's scope
- Tasks that grep, read, write, or other standard tools can handle
- Some "near misses" that sound similar but don't need this skill
- Include: debugging, testing, docs, CI/CD, dependency management, general coding

**JSON format:**
```json
{
  "skill_name": "<skill-name>",
  "description": "Eval set for <skill-name> trigger validation",
  "version": "1.0",
  "queries": [
    {
      "id": 1,
      "query": "src/engine/parser.rs の parse_file 関数がプロジェクト内のどこから呼ばれてるか調べてほしい",
      "should_trigger": true,
      "category": "refs",
      "notes": "cross-file reference search - core use case"
    }
  ]
}
```

Write the JSON to `/tmp/skill-tuner-evals-<skill-name>.json`.

### Step 3: Run skill-tuner review

```bash
skill-tuner review --skill <skill_dir> --evals /tmp/skill-tuner-evals-<skill-name>.json --open
```

This generates an interactive HTML review page and opens it in the browser.

### Step 4: Report

Tell the user:
- How many queries were generated (trigger / non-trigger breakdown)
- Where the HTML was generated
- That they can edit queries in the browser and export the updated eval set
- **最後に必ず「エクスポートしたら教えてください」と伝える**

## Workflow: Bench (Trigger Accuracy Test)

When the user wants to test/bench/tune a skill, follow ALL steps including the review AND bench:

### Step 1-4: Same as Eval Set Review above

First generate eval queries and run the review. After reporting, continue to Step 5.

### Step 5: Evaluate each query

For each query in the eval set, determine if it **would** trigger the target skill based on the skill's description and trigger phrases. Think carefully:
- Read the skill's `description` field in the frontmatter
- Check for keyword matches, semantic similarity, and intent alignment
- Consider edge cases where wording is ambiguous

Write the bench results as JSON to `/tmp/skill-tuner-bench-<skill-name>.json`:

```json
{
  "skill_name": "<skill-name>",
  "results": [
    {
      "id": 1,
      "query": "the original query text",
      "should_trigger": true,
      "actual_trigger": true,
      "reasoning": "Contains explicit 'codex' keyword matching trigger phrase",
      "category": "review"
    }
  ]
}
```

**Judgment rules for `actual_trigger`:**
- Set `true` if the query matches ANY trigger phrase or clearly falls within the skill's described use cases
- Set `false` if the query is outside the skill's scope, even if it sounds superficially similar
- For ambiguous cases, lean toward the expected outcome but note the ambiguity in `reasoning`

### Step 6: Run skill-tuner bench

```bash
skill-tuner bench --skill <skill_dir> --results /tmp/skill-tuner-bench-<skill-name>.json --open
```

### Step 7: Report bench results

Tell the user:
- Accuracy percentage and pass/fail counts
- Any failures with expected vs actual and reasoning
- Confusion matrix summary (TP/TN/FP/FN)
- Where the bench report HTML was generated
- If accuracy < 100%, suggest specific improvements to the skill's description or trigger phrases

## Workflow: Quick List

```bash
skill-tuner list
```

## Workflow: Validate

```bash
skill-tuner validate --skill ~/.claude/skills/<name>
```

Reports errors (name format, description length, missing evals) and warnings.
