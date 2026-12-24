use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;

/// Image bloc: an image that opens in full size, with an optional caption.
pub struct Image {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/image.stpl")]
struct ImageView {
    image: String,
    alt: String,
    placeholder: String,
    caption: String,
}

impl Image {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let view = ImageView {
            image: self.bloc.image(context, "image", 1600).await?,
            alt: self.bloc.text("alt"),
            placeholder: match self.bloc.flag("alt") {
                true => self.bloc.text("alt"),
                false => "image".to_owned(),
            },
            caption: self.bloc.html("description"),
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
        let image = ImageView {
            image: "/cache/a.jpg".to_owned(),
            alt: "L'image \"une\"".to_owned(),
            placeholder: "L'image \"une\"".to_owned(),
            caption: "<em>Légende</em>".to_owned(),
        };
        let bare = ImageView {
            image: String::new(),
            alt: String::new(),
            placeholder: "image".to_owned(),
            caption: String::new(),
        };

        assert_markup!(image.render_once().unwrap(), "image");
        assert_markup!(bare.render_once().unwrap(), "image-bare");
    }
}
