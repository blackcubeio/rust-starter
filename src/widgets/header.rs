use axum_cms::CmsException;
use blackcube_dcore::Element;
use sailfish::TemplateSimple;

use super::WidgetContext;
use super::navigation::{NavItem, home_url, nav_items};
use crate::views::*;

/// A translation of the current page, for the language switch.
struct TranslationLink {
    label: String,
    url: String,
}

/// Header of the site: the language switch, the home link, the Header menu and the mobile drawer.
pub struct Header<'a> {
    pub element: &'a Element,
    /// The sidebar of the page, written in the mobile drawer too.
    pub sidebar: &'a str,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/header.stpl")]
struct HeaderView<'a> {
    home_url: String,
    nav_items: Vec<NavItem>,
    translations: Vec<TranslationLink>,
    sidebar: &'a str,
}

impl Header<'_> {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let view = HeaderView {
            home_url: home_url(context).await?,
            nav_items: nav_items(context, "Header").await?,
            translations: self.translations(context).await?,
            sidebar: self.sidebar,
        };

        Ok(view.render_once()?)
    }

    async fn translations(&self, context: &WidgetContext) -> Result<Vec<TranslationLink>, CmsException> {
        let mut translations = Vec::new();

        for translation in self.element.translations(&context.records).await? {
            let link = translation.link(&context.records).await?;

            if let Some(link) = link {
                translations.push(TranslationLink {
                    label: translation.language_id().unwrap_or_default().to_uppercase(),
                    url: link.href(),
                });
            }
        }

        Ok(translations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let nav_item = |name: &str, url: Option<&str>| NavItem {
            name: name.to_owned(),
            route: String::new(),
            url: url.map(str::to_owned),
        };
        let header = HeaderView {
            home_url: "/fr".to_owned(),
            nav_items: vec![
                nav_item("À propos & plus", Some("/a-propos")),
                nav_item("L'aide", None),
                nav_item("Contact", Some("/contactez-nous")),
            ],
            translations: vec![TranslationLink {
                label: "EN".to_owned(),
                url: "/en".to_owned(),
            }],
            sidebar: "<nav>menu</nav>",
        };
        let bare = HeaderView {
            home_url: "/".to_owned(),
            nav_items: Vec::new(),
            translations: Vec::new(),
            sidebar: "",
        };

        assert_markup!(header.render_once().unwrap(), "header");
        assert_markup!(bare.render_once().unwrap(), "header-bare");
    }
}
