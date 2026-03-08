pub mod report;
pub mod review;

/// テンプレート中の `{{...}}` プレースホルダを 1 パスで置換する。
///
/// 置換後の値に別プレースホルダが含まれていても再展開しない。
pub fn render_template(template: &str, replacements: &[(&str, &str)]) -> String {
    let mut result = String::with_capacity(template.len());
    let mut cursor = 0;

    while let Some(open_rel) = template[cursor..].find("{{") {
        let open = cursor + open_rel;
        result.push_str(&template[cursor..open]);

        let after_open = open + 2;
        let Some(close_rel) = template[after_open..].find("}}") else {
            result.push_str(&template[open..]);
            return result;
        };
        let close = after_open + close_rel + 2;
        let token = &template[open..close];

        if let Some((_, value)) = replacements.iter().find(|(key, _)| *key == token) {
            result.push_str(value);
        } else {
            result.push_str(token);
        }

        cursor = close;
    }

    if cursor < template.len() {
        result.push_str(&template[cursor..]);
    }

    result
}

/// HTML テキストノード・属性値向けに文字列をエスケープする。
pub fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

/// シリアライズ済み JSON を inline `<script>` 文脈で安全に使える形へ変換する。
///
/// - `</script>` での脱出を防ぐため `</` を `<\/` に変換する
/// - JavaScript パース安定化のため U+2028/U+2029 をエスケープする
pub fn escape_json_for_inline_script(input: String) -> String {
    input
        .replace("</", "<\\/")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_template_does_not_reexpand_inserted_placeholders() {
        let template = "<h1>{{A}}</h1><pre>{{B}}</pre>";
        let rendered = render_template(template, &[("{{A}}", "{{B}}"), ("{{B}}", "value")]);

        assert_eq!(rendered, "<h1>{{B}}</h1><pre>value</pre>");
    }

    #[test]
    fn test_escape_html() {
        let escaped = escape_html("<script>alert('x') & \"y\"</script>");
        assert_eq!(
            escaped,
            "&lt;script&gt;alert(&#x27;x&#x27;) &amp; &quot;y&quot;&lt;/script&gt;"
        );
    }

    #[test]
    fn test_escape_json_for_inline_script() {
        let raw = "\"</script>\u{2028}\u{2029}\"".to_string();
        let escaped = escape_json_for_inline_script(raw);
        assert_eq!(escaped, "\"<\\/script>\\u2028\\u2029\"");
    }

    #[test]
    fn test_render_template_unmatched_placeholder_kept() {
        let template = "<p>{{KNOWN}}</p><p>{{UNKNOWN}}</p>";
        let rendered = render_template(template, &[("{{KNOWN}}", "value")]);
        assert_eq!(rendered, "<p>value</p><p>{{UNKNOWN}}</p>");
    }

    #[test]
    fn test_render_template_unclosed_braces() {
        let template = "before {{OPEN without close";
        let rendered = render_template(template, &[("{{OPEN}}", "val")]);
        // 閉じ `}}` がないため、テキストがそのまま出力される
        assert_eq!(rendered, "before {{OPEN without close");
    }

    #[test]
    fn test_render_template_empty_replacements() {
        let template = "no placeholders here";
        let rendered = render_template(template, &[]);
        assert_eq!(rendered, "no placeholders here");
    }
}
