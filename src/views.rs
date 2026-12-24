//! What every template calls by its name: the helpers and the partials of `views/partials`.
//!
//! A partial is a struct that carries its values and names its template: `<%+ Logo { … } %>` writes it in another
//! template.

use sailfish::TemplateSimple;
use sailfish::runtime::escape::escape_to_string;

use crate::forms::ContactField;

/// An attribute and the space before it: nothing without a value, the name alone for an empty value.
pub fn attr(name: &str, value: Option<&str>) -> String {
    match value {
        None => String::new(),
        Some("") => format!(" {name}"),
        Some(value) => {
            let mut attribute = format!(" {name}=\"");

            escape_to_string(value, &mut attribute);
            attribute.push('"');
            attribute
        }
    }
}

/// The classes of an element: the values that are a class, `None` or empty for the ones left out.
pub fn classes(values: &[Option<&str>]) -> String {
    values
        .iter()
        .flatten()
        .filter(|value| value.is_empty() == false)
        .copied()
        .collect::<Vec<&str>>()
        .join(" ")
}

/// A text of the page as `Html::encode()` of the Yii starter writes it: `&`, `<` and `>` are encoded, the quotes are
/// kept, which `<%= %>` encodes.
pub fn encode(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The Tailwind classes of a heading, by level.
pub fn heading_class(level: i64) -> &'static str {
    match level {
        1 => "text-4xl sm:text-5xl md:text-6xl lg:text-7xl xl:text-8xl font-bold tracking-tight leading-none",
        2 => "text-3xl sm:text-4xl md:text-5xl lg:text-6xl font-bold tracking-tight leading-none",
        3 => "text-2xl md:text-3xl font-semibold tracking-tight",
        4 => "text-xl font-semibold tracking-tight",
        5 => "text-lg font-semibold tracking-tight",
        _ => "text-base font-semibold tracking-tight",
    }
}

/// A link of a bloc: written when both its label and its address are given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub label: String,
    pub url: String,
}

/// A field of the contact form: an input of `kind`, a textarea without.
#[derive(TemplateSimple)]
#[template(path = "partials/contact-field.stpl")]
pub struct ContactInput<'a> {
    pub field: &'a ContactField,
    pub kind: Option<&'a str>,
    pub autocomplete: &'a str,
    pub placeholder: &'a str,
}

/// What an error page tells when it has no Error bloc.
#[derive(TemplateSimple)]
#[template(path = "partials/error-default.stpl")]
pub struct ErrorDefault<'a> {
    pub code: u16,
    pub title: &'a str,
    /// HTML allowed.
    pub description: &'a str,
    pub detail_label: &'a str,
    pub detail: &'a str,
    /// Classes added to the frame of the detail.
    pub detail_class: &'a str,
    pub code_class: Option<&'a str>,
}

/// A question that unfolds its answer.
#[derive(TemplateSimple)]
#[template(path = "partials/faq-item.stpl")]
pub struct FaqItem<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub css_class: &'a str,
}

/// The link of a feature card.
#[derive(TemplateSimple)]
#[template(path = "partials/feature-link.stpl")]
pub struct FeatureLink<'a> {
    pub label: &'a str,
    pub url: &'a str,
}

/// The symbol of Blackcube.
#[derive(TemplateSimple)]
#[template(path = "partials/logo.stpl")]
pub struct Logo<'a> {
    pub css_class: &'a str,
}

/// What the tests of the widgets compare a template with: the markup the Eta views of the NestJS starter give for
/// the same values, captured by `tests/golden/capture.cjs`.
#[cfg(test)]
pub mod testing {
    use std::sync::LazyLock;

    use regex::Regex;

    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").expect("a valid pattern"));
    static BLANKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("a valid pattern"));

    /// The tags and the texts of a markup, one after the other: the blanks between them are not compared, and a quote
    /// reads the same under the two names it is encoded with.
    pub fn markup(html: &str) -> Vec<String> {
        let html = html.replace("&#039;", "&apos;");
        let mut parts = Vec::new();
        let mut position = 0;

        for tag in TAG.find_iter(&html) {
            parts.push(&html[position..tag.start()]);
            parts.push(tag.as_str());
            position = tag.end();
        }
        parts.push(&html[position..]);

        parts
            .into_iter()
            .map(|part| BLANKS.replace_all(part, " ").trim().to_owned())
            .filter(|part| part.is_empty() == false)
            .collect()
    }

    /// Fails when a template does not write the markup of its reference.
    #[macro_export]
    macro_rules! assert_markup {
        ($rendered:expr, $reference:literal) => {
            assert_eq!(
                $crate::views::testing::markup(&$rendered),
                $crate::views::testing::markup(include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/golden/",
                    $reference,
                    ".html"
                )))
            )
        };
    }
}
