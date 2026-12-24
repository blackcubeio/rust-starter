use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// Feature bloc: a card with an icon, a title, a text and an optional link.
pub struct Feature {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/feature.stpl")]
struct FeatureView {
    icon: String,
    title: String,
    description: String,
    link: Option<Link>,
}

impl Feature {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let link_label = context.translate("Learn more", "app-common").await?;
        let view = FeatureView {
            icon: self.bloc.svg(context, "icon", "w-5 h-5").await?,
            title: self.bloc.html("title"),
            description: self.bloc.html("description"),
            link: self.bloc.link(context, "", Some(&link_label)).await?,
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
        let feature = FeatureView {
            icon: "<svg class=\"w-5 h-5\"></svg>".to_owned(),
            title: "Rapide".to_owned(),
            description: "Une <strong>description</strong>".to_owned(),
            link: Some(Link {
                label: "En savoir plus & davantage".to_owned(),
                url: "/fr/a?b=1&c=2".to_owned(),
            }),
        };
        let bare = FeatureView {
            icon: String::new(),
            title: String::new(),
            description: String::new(),
            link: None,
        };

        assert_markup!(feature.render_once().unwrap(), "feature");
        assert_markup!(bare.render_once().unwrap(), "feature-bare");
    }
}
