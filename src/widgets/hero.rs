use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// Hero of a page: the properties of the element itself.
pub struct Hero {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/hero.stpl")]
struct HeroView {
    image: String,
    alt: String,
    overline: String,
    title: String,
    description: String,
    primary: Option<Link>,
    secondary: Option<Link>,
}

impl Hero {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let view = HeroView {
            image: self.bloc.image(context, "image", 1800).await?,
            alt: self.bloc.text("alt"),
            overline: self.bloc.html("overline"),
            title: self.bloc.html("title"),
            description: self.bloc.rich("description"),
            primary: self.bloc.link(context, "", None).await?,
            secondary: self.bloc.link(context, "secondary", None).await?,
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
        let hero = HeroView {
            image: "/cache/hero.jpg".to_owned(),
            alt: "L'image \"une\"".to_owned(),
            overline: "Sur<em>titre</em>".to_owned(),
            title: "Un <em>titre</em>".to_owned(),
            description: "<p>Une description.</p>".to_owned(),
            primary: Some(Link {
                label: "Commencer <b>ici</b>".to_owned(),
                url: "/fr/debut?a=1&b=2".to_owned(),
            }),
            secondary: Some(Link {
                label: "L'autre & la suite".to_owned(),
                url: "/fr/suite".to_owned(),
            }),
        };
        let bare = HeroView {
            image: String::new(),
            alt: String::new(),
            overline: String::new(),
            title: String::new(),
            description: String::new(),
            primary: None,
            secondary: None,
        };

        assert_markup!(hero.render_once().unwrap(), "hero");
        assert_markup!(bare.render_once().unwrap(), "hero-bare");
    }
}
