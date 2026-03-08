use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalSet {
    pub skill_name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    pub queries: Vec<Query>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Query {
    pub id: u32,
    pub query: String,
    pub should_trigger: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

pub fn load_eval_set(path: &Path) -> Result<EvalSet> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read eval set file: {}", path.display()))?;

    let raw: serde_json::Value = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse eval set JSON: {}", path.display()))?;

    let obj = raw
        .as_object()
        .with_context(|| "Eval set JSON must be an object")?;

    // 形式判定: 標準形式は "queries"、旧形式は "evals"
    if obj.contains_key("queries") {
        // 標準形式: そのままデシリアライズ
        let eval_set: EvalSet = serde_json::from_value(raw)
            .with_context(|| "Failed to parse standard eval set format")?;
        Ok(eval_set)
    } else if obj.contains_key("evals") {
        // 旧形式: 手動で標準形式へ変換
        let skill_name = obj
            .get("skill_name")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let description = obj
            .get("description")
            .and_then(|v| v.as_str())
            .map(String::from);
        let version = obj
            .get("version")
            .and_then(|v| v.as_str())
            .map(String::from);

        let evals = obj
            .get("evals")
            .and_then(|v| v.as_array())
            .with_context(|| "Legacy format 'evals' field must be an array")?;

        let mut queries = Vec::new();
        for (i, entry) in evals.iter().enumerate() {
            let entry_obj = entry
                .as_object()
                .with_context(|| format!("Eval entry {} must be an object", i))?;

            let prompt = entry_obj
                .get("prompt")
                .and_then(|v| v.as_str())
                .with_context(|| format!("Eval entry {} missing 'prompt' field", i))?;

            let id = match entry_obj.get("id").and_then(|v| v.as_u64()) {
                Some(v) => u32::try_from(v).with_context(|| {
                    format!("Eval entry {} has id {} which exceeds u32::MAX", i, v)
                })?,
                None => (i + 1) as u32,
            };

            let category = entry_obj
                .get("category")
                .and_then(|v| v.as_str())
                .map(String::from);
            let notes = entry_obj
                .get("notes")
                .and_then(|v| v.as_str())
                .map(String::from);

            queries.push(Query {
                id,
                query: prompt.to_string(),
                should_trigger: true, // 旧形式に should_trigger はないため true を既定値にする
                category,
                notes,
            });
        }

        Ok(EvalSet {
            skill_name,
            description,
            version,
            queries,
        })
    } else {
        anyhow::bail!(
            "Unrecognized eval set format in {}: expected 'queries' or 'evals' field",
            path.display()
        );
    }
}

#[allow(dead_code)]
pub fn save_eval_set(eval_set: &EvalSet, path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
    }

    let json = serde_json::to_string_pretty(eval_set)
        .with_context(|| "Failed to serialize eval set to JSON")?;

    std::fs::write(path, json)
        .with_context(|| format!("Failed to write eval set file: {}", path.display()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn write_temp_json(content: &str) -> std::path::PathBuf {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("skill-tuner-eval-store-test-{ts}.json"));
        std::fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn test_load_eval_set_legacy_id_overflow_returns_error() {
        let path = write_temp_json(
            r#"{
  "skill_name": "test-skill",
  "evals": [
    { "id": 4294967296, "prompt": "overflow id" }
  ]
}"#,
        );

        let result = load_eval_set(&path);
        std::fs::remove_file(&path).unwrap();

        assert!(result.is_err());
        let err = format!("{:?}", result.err().unwrap());
        assert!(err.contains("exceeds u32::MAX"));
    }

    #[test]
    fn test_load_eval_set_standard_format() {
        let path = write_temp_json(
            r#"{
  "skill_name": "test-skill",
  "description": "Test",
  "version": "1.0",
  "queries": [
    { "id": 1, "query": "hello", "should_trigger": true },
    { "id": 2, "query": "bye", "should_trigger": false, "category": "negative", "notes": "note" }
  ]
}"#,
        );

        let result = load_eval_set(&path).unwrap();
        std::fs::remove_file(&path).unwrap();

        assert_eq!(result.skill_name, "test-skill");
        assert_eq!(result.description.as_deref(), Some("Test"));
        assert_eq!(result.version.as_deref(), Some("1.0"));
        assert_eq!(result.queries.len(), 2);
        assert_eq!(result.queries[0].query, "hello");
        assert!(result.queries[0].should_trigger);
        assert!(!result.queries[1].should_trigger);
        assert_eq!(result.queries[1].category.as_deref(), Some("negative"));
        assert_eq!(result.queries[1].notes.as_deref(), Some("note"));
    }

    #[test]
    fn test_load_eval_set_unrecognized_format() {
        let path = write_temp_json(r#"{ "skill_name": "test", "unknown_field": [] }"#);
        let result = load_eval_set(&path);
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_err());
        let err = format!("{:?}", result.err().unwrap());
        assert!(err.contains("Unrecognized eval set format"));
    }

    #[test]
    fn test_load_eval_set_legacy_without_id_assigns_sequential_id() {
        let path = write_temp_json(
            r#"{
  "skill_name": "test-skill",
  "evals": [
    { "prompt": "first" },
    { "prompt": "second" }
  ]
}"#,
        );

        let result = load_eval_set(&path).unwrap();
        std::fs::remove_file(&path).unwrap();

        assert_eq!(result.queries.len(), 2);
        assert_eq!(result.queries[0].id, 1);
        assert_eq!(result.queries[1].id, 2);
    }
}
