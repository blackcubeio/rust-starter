use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;

/// Image group: the consecutive Image blocs in a grid.
pub struct Images {
    pub blocs: Vec<ElasticReader>,
}

struct Picture {
    image: String,
    alt: String,
    placeholder: String,
    caption: String,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/images.stpl")]
struct ImagesView {
    images: Vec<Picture>,
}

impl Images {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let mut images = Vec::new();

        for bloc in &self.blocs {
            images.push(Picture {
                image: bloc.image(context, "image", 1024).await?,
                alt: bloc.text("alt"),
                placeholder: match bloc.flag("alt") {
                    true => bloc.text("alt"),
                    false => "image".to_owned(),
                },
                caption: bloc.html("description"),
            });
        }

        Ok(ImagesView { images }.render_once()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let images = ImagesView {
            images: vec![
                Picture {
                    image: "/cache/a.jpg".to_owned(),
                    alt: "A & B".to_owned(),
                    placeholder: "A & B".to_owned(),
                    caption: "Légende".to_owned(),
                },
                Picture {
                    image: String::new(),
                    alt: String::new(),
                    placeholder: "image".to_owned(),
                    caption: String::new(),
                },
            ],
        };

        assert_markup!(images.render_once().unwrap(), "images");
    }
}
