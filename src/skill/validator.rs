use super::loader::Skill;

pub struct ValidationResult {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// スキルの構造とメタデータを検証する。
///
/// 主な検証項目:
/// - `name` が kebab-case（小文字 ascii・数字・ハイフン、先頭末尾ハイフン禁止）かつ 64 文字以下
/// - `description` が 1024 文字以下
/// - `description` に角括弧 `[]` を含まない
/// - スキル配下に `evals/` ディレクトリが存在する
/// - `references/` が存在する場合、壊れたシンボリックリンクがない
pub fn validate(skill: &Skill) -> ValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    // --- name の検証 ---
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

    // --- description の検証 ---
    let desc = &skill.frontmatter.description;

    // バイト長 <= 1024 なら文字数も必ず <= 1024 なので chars().count() を省略できる
    if desc.len() > 1024 {
        let desc_char_count = desc.chars().count();
        if desc_char_count > 1024 {
            errors.push(format!(
                "description must be <= 1024 characters (got {})",
                desc_char_count
            ));
        }
    }

    if desc.contains('[') || desc.contains(']') {
        errors.push(
            "description must not contain square brackets '[]' \
             (they can interfere with prompt injection)"
                .to_string(),
        );
    }

    // --- ディレクトリ構造の検証 ---
    let evals_dir = skill.path.join("evals");
    if !evals_dir.is_dir() {
        errors.push(format!(
            "evals/ directory not found at {}",
            evals_dir.display()
        ));
    }

    let refs_dir = skill.path.join("references");
    if refs_dir.is_dir() {
        // 壊れたシンボリックリンクや読めないエントリを確認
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

/// 文字列が kebab-case として妥当か判定する。
///
/// 判定ルール:
/// - 小文字 ASCII (`a-z`)、数字 (`0-9`)、ハイフン (`-`) のみ
/// - 先頭・末尾をハイフンにしない
/// - 空文字列は不可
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

    fn make_skill(name: &str, description: &str, path: &std::path::Path) -> Skill {
        Skill {
            frontmatter: crate::skill::loader::SkillFrontmatter {
                name: name.to_string(),
                description: description.to_string(),
                allowed_tools: None,
                argument_hint: None,
            },
            body: String::new(),
            path: path.to_path_buf(),
        }
    }

    fn make_temp_skill_dir() -> std::path::PathBuf {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("skill-tuner-validator-test-{ts}"));
        std::fs::create_dir_all(dir.join("evals")).unwrap();
        dir
    }

    #[test]
    fn test_validate_valid_skill() {
        let dir = make_temp_skill_dir();
        let skill = make_skill("my-skill", "A valid description", &dir);
        let result = validate(&skill);
        assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_validate_empty_name() {
        let dir = make_temp_skill_dir();
        let skill = make_skill("", "desc", &dir);
        let result = validate(&skill);
        assert!(result
            .errors
            .iter()
            .any(|e| e.contains("must not be empty")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_validate_name_too_long() {
        let dir = make_temp_skill_dir();
        let long_name = "a".repeat(65);
        let skill = make_skill(&long_name, "desc", &dir);
        let result = validate(&skill);
        assert!(result.errors.iter().any(|e| e.contains("<= 64")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_validate_description_with_brackets() {
        let dir = make_temp_skill_dir();
        let skill = make_skill("my-skill", "desc with [brackets]", &dir);
        let result = validate(&skill);
        assert!(result.errors.iter().any(|e| e.contains("square brackets")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_validate_description_multibyte_under_limit() {
        let dir = make_temp_skill_dir();
        // 1024文字のマルチバイト文字列 (バイト長は 3072)
        let desc = "あ".repeat(1024);
        let skill = make_skill("my-skill", &desc, &dir);
        let result = validate(&skill);
        assert!(
            !result
                .errors
                .iter()
                .any(|e| e.contains("description must be <=")),
            "1024文字のマルチバイト description はエラーにならないべき"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_validate_description_multibyte_over_limit() {
        let dir = make_temp_skill_dir();
        let desc = "あ".repeat(1025);
        let skill = make_skill("my-skill", &desc, &dir);
        let result = validate(&skill);
        assert!(result.errors.iter().any(|e| e.contains("got 1025")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_validate_missing_evals_dir() {
        let dir = std::env::temp_dir().join(format!(
            "skill-tuner-validator-no-evals-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        // evals/ を作らない
        let skill = make_skill("my-skill", "desc", &dir);
        let result = validate(&skill);
        assert!(result
            .errors
            .iter()
            .any(|e| e.contains("evals/ directory not found")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
