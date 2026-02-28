use super::loader::Skill;

pub struct ValidationResult {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Validate a skill's structure and metadata.
///
/// Checks performed:
/// - `name` is kebab-case (lowercase ascii, digits, hyphens; no leading/trailing hyphens) and <= 64 chars
/// - `description` is <= 1024 chars
/// - `description` does not contain square brackets `[]`
/// - `evals/` directory exists under the skill path
/// - If `references/` directory exists, warn about any broken symlinks
pub fn validate(skill: &Skill) -> ValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    // --- Name validation ---
    let name = &skill.frontmatter.name;

    if name.is_empty() {
        errors.push("name must not be empty".to_string());
    } else {
        if name.len() > 64 {
            errors.push(format!(
                "name must be <= 64 characters (got {})",
                name.len()
            ));
        }
        if !is_kebab_case(name) {
            errors.push(format!(
                "name '{}' is not valid kebab-case (only lowercase a-z, 0-9, hyphens; \
                 must not start or end with a hyphen)",
                name
            ));
        }
    }

    // --- Description validation ---
    let desc = &skill.frontmatter.description;

    if desc.len() > 1024 {
        errors.push(format!(
            "description must be <= 1024 characters (got {})",
            desc.len()
        ));
    }

    if desc.contains('[') || desc.contains(']') {
        errors.push(
            "description must not contain square brackets '[]' \
             (they can interfere with prompt injection)"
                .to_string(),
        );
    }

    // --- Directory structure ---
    let evals_dir = skill.path.join("evals");
    if !evals_dir.is_dir() {
        errors.push(format!(
            "evals/ directory not found at {}",
            evals_dir.display()
        ));
    }

    let refs_dir = skill.path.join("references");
    if refs_dir.is_dir() {
        // Check for broken symlinks or unreadable entries
        match std::fs::read_dir(&refs_dir) {
            Ok(entries) => {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_symlink() && !path.exists() {
                        warnings.push(format!("broken symlink in references/: {}", path.display()));
                    }
                }
            }
            Err(e) => {
                warnings.push(format!("could not read references/ directory: {}", e));
            }
        }
    } else {
        warnings.push("references/ directory does not exist (optional)".to_string());
    }

    ValidationResult { errors, warnings }
}

/// Check whether a string is valid kebab-case.
///
/// Rules:
/// - Only lowercase ASCII letters (`a-z`), digits (`0-9`), and hyphens (`-`)
/// - Must not start or end with a hyphen
/// - Must not be empty
fn is_kebab_case(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    if s.starts_with('-') || s.ends_with('-') {
        return false;
    }
    s.chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kebab_case_valid() {
        assert!(is_kebab_case("my-skill"));
        assert!(is_kebab_case("a"));
        assert!(is_kebab_case("skill-v2"));
        assert!(is_kebab_case("abc-123-def"));
    }

    #[test]
    fn test_kebab_case_invalid() {
        assert!(!is_kebab_case(""));
        assert!(!is_kebab_case("-leading"));
        assert!(!is_kebab_case("trailing-"));
        assert!(!is_kebab_case("MySkill"));
        assert!(!is_kebab_case("my_skill"));
        assert!(!is_kebab_case("UPPER"));
        assert!(!is_kebab_case("has space"));
        assert!(!is_kebab_case("special!char"));
    }
}
