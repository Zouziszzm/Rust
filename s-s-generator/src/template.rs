use std::collections::HashMap;

use crate::frontmatter::FrontMatter;

/// Apply front-matter values and content into a template string.
/// Any `{{placeholder}}` that has no matching value is removed from the output.
pub fn apply_template(template: &str, front_matter: &FrontMatter, content: &str) -> String {
    let mut values: HashMap<String, String> = HashMap::new();
    values.insert("content".to_string(), content.to_string());

    if let Some(title) = &front_matter.title {
        values.insert("title".to_string(), title.clone());
    }
    if let Some(date) = &front_matter.date {
        values.insert("date".to_string(), date.clone());
    }
    if let Some(desc) = &front_matter.description {
        values.insert("description".to_string(), desc.clone());
    }

    let mut output = template.to_string();
    for (key, value) in &values {
        output = output.replace(&format!("{{{{{key}}}}}"), value);
    }

    // Strip any leftover {{placeholders}} so they don't appear in the output
    strip_leftover_placeholders(&output)
}

/// Remove any remaining `{{...}}` tokens that were not filled in.
fn strip_leftover_placeholders(s: &str) -> String {
    let mut result = s.to_string();
    while let Some(start) = result.find("{{") {
        if let Some(end) = result[start..].find("}}") {
            result.drain(start..start + end + 2);
        } else {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fm(title: Option<&str>, date: Option<&str>) -> FrontMatter {
        FrontMatter {
            title: title.map(str::to_string),
            date: date.map(str::to_string),
            description: None,
            template: None,
        }
    }

    #[test]
    fn replaces_placeholders() {
        let template = "<html><title>{{title}}</title><body>{{content}}</body></html>";
        let result = apply_template(template, &fm(Some("Test"), None), "<p>Hi</p>");
        assert!(result.contains("<title>Test</title>"));
        assert!(result.contains("<p>Hi</p>"));
        assert!(!result.contains("{{title}}"));
    }

    #[test]
    fn strips_unfilled_placeholders() {
        let template = "<p class=\"date\">{{date}}</p><div>{{content}}</div>";
        // No date in front-matter: {{date}} should vanish
        let result = apply_template(template, &fm(Some("T"), None), "body");
        assert!(!result.contains("{{date}}"));
        assert!(result.contains("body"));
    }

    #[test]
    fn description_placeholder() {
        let template = "<meta name=\"description\" content=\"{{description}}\">{{content}}";
        let mut front = fm(None, None);
        front.description = Some("A cool page".to_string());
        let result = apply_template(template, &front, "");
        assert!(result.contains("A cool page"));
    }
}

