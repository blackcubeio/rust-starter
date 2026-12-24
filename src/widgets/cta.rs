use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// Call to action bloc: a title, a text and a button on an inverted band.
pub struct Cta {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/cta.stpl")]
struct CtaView {
    level: i64,
    title: String,
    description: String,
    button: Option<Link>,
}

impl Cta {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let view = CtaView {
            level: self.bloc.heading_level(),
            title: self.bloc.html("title"),
            description: self.bloc.rich("description"),
            button: self.bloc.link(context, "", None).await?,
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
        let cta = CtaView {
            level: 4,
            title: "Passez à <br>la suite".to_owned(),
            description: "<p>Une description.</p>".to_owned(),
            button: Some(Link {
                label: "Nous écrire & plus d'infos".to_owned(),
                url: "https://example.com/contact?a=1&b=2".to_owned(),
            }),
        };
        let bare = CtaView {
            level: 2,
            title: String::new(),
            description: String::new(),
            button: None,
        };

        assert_markup!(cta.render_once().unwrap(), "cta");
        assert_markup!(bare.render_once().unwrap(), "cta-bare");
    }
}
