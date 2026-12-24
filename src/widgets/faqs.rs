use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// FAQ group: the consecutive FAQ blocs, the Section bloc before them as title.
pub struct Faqs {
    pub blocs: Vec<ElasticReader>,
    /// The Section bloc taken as title.
    pub header: Option<ElasticReader>,
}

struct Question {
    title: String,
    description: String,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/faqs.stpl")]
struct FaqsView {
    level: i64,
    title: String,
    description: String,
    faqs: Vec<Question>,
}

impl Faqs {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let title = self
            .header
            .as_ref()
            .map(|header| header.html("title"))
            .unwrap_or_default();
        let default_title = match context.locale.as_str() {
            "fr" => "Questions fréquentes",
            _ => "Frequently asked questions",
        };
        let view = FaqsView {
            level: self.header.as_ref().map_or(2, ElasticReader::heading_level),
            title: match title.is_empty() {
                true => default_title.to_owned(),
                false => title,
            },
            description: self
                .header
                .as_ref()
                .map(|header| header.rich("description"))
                .unwrap_or_default(),
            faqs: self
                .blocs
                .iter()
                .map(|bloc| Question {
                    title: bloc.text("title"),
                    description: bloc.rich("description"),
                })
                .collect(),
        };

        Ok(view.render_once()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let faqs = FaqsView {
            level: 3,
            title: "Questions fréquentes".to_owned(),
            description: "<p>Une description.</p>".to_owned(),
            faqs: vec![
                Question {
                    title: "A ?".to_owned(),
                    description: "<p>a</p>".to_owned(),
                },
                Question {
                    title: "B ?".to_owned(),
                    description: String::new(),
                },
            ],
        };

        assert_markup!(faqs.render_once().unwrap(), "faqs");
    }
}
