use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// Content bloc: rich text, with an optional image on its left or on its right.
pub struct Content {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/content.stpl")]
struct ContentView {
    position: String,
    image: String,
    alt: String,
    description: String,
}

impl Content {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let view = ContentView {
            position: self.bloc.choice("position", &["left", "right"], "right"),
            image: self.bloc.image(context, "image", 1024).await?,
            alt: self.bloc.text("alt"),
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
        let content = ContentView {
            position: "left".to_owned(),
            image: "/cache/a.jpg".to_owned(),
            alt: "L'image \"une\"".to_owned(),
            description: "<p>Une description.</p>".to_owned(),
        };
        let text = ContentView {
            position: "right".to_owned(),
            image: String::new(),
            alt: String::new(),
            description: "<p>Une description.</p>".to_owned(),
        };
        let bare = ContentView {
            position: "right".to_owned(),
            image: String::new(),
            alt: String::new(),
            description: String::new(),
        };

        assert_markup!(content.render_once().unwrap(), "content");
        assert_markup!(text.render_once().unwrap(), "content-text");
        assert_markup!(bare.render_once().unwrap(), "content-bare");
    }
}
