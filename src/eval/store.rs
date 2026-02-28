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

    // Detect format: standard has "queries", legacy has "evals"
    if obj.contains_key("queries") {
        // Standard format: deserialize directly
        let eval_set: EvalSet = serde_json::from_value(raw)
            .with_context(|| "Failed to parse standard eval set format")?;
        Ok(eval_set)
    } else if obj.contains_key("evals") {
        // Legacy format: manually convert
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

            let id = entry_obj
                .get("id")
                .and_then(|v| v.as_u64())
                .map(|v| v as u32)
                .unwrap_or((i + 1) as u32);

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
                should_trigger: true, // Legacy format has no should_trigger; default to true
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
