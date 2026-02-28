use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct SkillFrontmatter {
    pub name: String,
    pub description: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub allowed_tools: Option<Vec<String>>,
    #[serde(default)]
    #[allow(dead_code)]
    pub argument_hint: Option<String>,
}

#[derive(Debug)]
pub struct Skill {
    pub frontmatter: SkillFrontmatter,
    #[allow(dead_code)]
    pub body: String,
    pub path: std::path::PathBuf,
}

/// Load a skill from its directory by reading and parsing SKILL.md.
///
/// The SKILL.md format uses YAML frontmatter delimited by `---`:
/// ```text
/// ---
/// name: skill-name
/// description: |
///   Multi-line description...
/// ---
/// # Body content here
/// ```
pub fn load_skill(skill_dir: &Path) -> Result<Skill> {
    let skill_md_path = skill_dir.join("SKILL.md");
    let content = std::fs::read_to_string(&skill_md_path)
        .with_context(|| format!("Failed to read {}", skill_md_path.display()))?;

    let (frontmatter, body) = parse_frontmatter(&content)
        .with_context(|| format!("Failed to parse frontmatter in {}", skill_md_path.display()))?;

    Ok(Skill {
        frontmatter,
        body,
        path: skill_dir.to_path_buf(),
    })
}

/// Split content on `---` delimiters and parse the YAML frontmatter block.
fn parse_frontmatter(content: &str) -> Result<(SkillFrontmatter, String)> {
    let trimmed = content.trim_start();

    // Content must start with "---"
    let rest = trimmed
        .strip_prefix("---")
        .context("SKILL.md must start with '---' (YAML frontmatter delimiter)")?;

    // Find the closing "---"
    let closing_pos = rest
        .find("\n---")
        .context("Missing closing '---' for YAML frontmatter")?;

    let yaml_str = &rest[..closing_pos];
    // Body starts after the closing "---" line
    let after_closing = &rest[closing_pos + 4..]; // skip "\n---"
    let body = after_closing.trim_start_matches('\n').to_string();

    let frontmatter: SkillFrontmatter =
        serde_yaml::from_str(yaml_str).context("Failed to parse YAML frontmatter")?;

    Ok((frontmatter, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_frontmatter_basic() {
        let content = "---\nname: my-skill\ndescription: A test skill\n---\n# Hello\nBody here.\n";
        let (fm, body) = parse_frontmatter(content).unwrap();
        assert_eq!(fm.name, "my-skill");
        assert_eq!(fm.description, "A test skill");
        assert!(body.contains("# Hello"));
        assert!(body.contains("Body here."));
    }

    #[test]
    fn test_parse_frontmatter_multiline_description() {
        let content = "\
---
name: astro-sight
description: |
  This is a multi-line
  description for testing.
allowed_tools:
  - tool_a
  - tool_b
argument_hint: \"<file>\"
---
# Skill body
Content goes here.
";
        let (fm, body) = parse_frontmatter(content).unwrap();
        assert_eq!(fm.name, "astro-sight");
        assert!(fm.description.contains("multi-line"));
        assert_eq!(fm.allowed_tools.unwrap(), vec!["tool_a", "tool_b"]);
        assert_eq!(fm.argument_hint.unwrap(), "<file>");
        assert!(body.contains("# Skill body"));
    }

    #[test]
    fn test_parse_frontmatter_missing_opening() {
        let content = "name: oops\n---\nbody\n";
        assert!(parse_frontmatter(content).is_err());
    }

    #[test]
    fn test_parse_frontmatter_missing_closing() {
        let content = "---\nname: oops\n";
        assert!(parse_frontmatter(content).is_err());
    }
}
