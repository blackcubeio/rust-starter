use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::views::*;

use super::navigation::{NavItem, home_url, nav_items};

/// Footer of the site: the home link and the Footer menu of the current language.
pub struct Footer;

#[derive(TemplateSimple)]
#[template(path = "widgets/footer.stpl")]
struct FooterView {
    home_url: String,
    nav_items: Vec<NavItem>,
}

impl Footer {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let view = FooterView {
            home_url: home_url(context).await?,
            nav_items: nav_items(context, "Footer").await?,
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
        let footer = FooterView {
            home_url: "/fr".to_owned(),
            nav_items: vec![NavItem {
                name: "Mentions & crédits".to_owned(),
                route: String::new(),
                url: Some("/mentions".to_owned()),
            }],
        };

        assert_markup!(footer.render_once().unwrap(), "footer");
    }
}
