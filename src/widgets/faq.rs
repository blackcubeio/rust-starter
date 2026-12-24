use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// FAQ bloc: a question that unfolds its answer.
pub struct Faq {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/faq.stpl")]
struct FaqView {
    title: String,
    description: String,
}

impl Faq {
    pub async fn render(&self, _context: &WidgetContext) -> Result<String, CmsException> {
        let view = FaqView {
            title: self.bloc.text("title"),
            description: self.bloc.rich("description"),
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
        let faq = FaqView {
            title: "Une <em>question</em> ?".to_owned(),
            description: "<p>Une réponse.</p>".to_owned(),
        };
        let bare = FaqView {
            title: "Sans réponse".to_owned(),
            description: String::new(),
        };

        assert_markup!(faq.render_once().unwrap(), "faq");
        assert_markup!(bare.render_once().unwrap(), "faq-bare");
    }
}
