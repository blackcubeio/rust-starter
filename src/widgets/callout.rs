use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// Callout bloc: a framed note, coloured by its level.
pub struct Callout {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/callout.stpl")]
struct CalloutView {
    frame_class: &'static str,
    title: String,
    description: String,
}

impl Callout {
    pub async fn render(&self, _context: &WidgetContext) -> Result<String, CmsException> {
        let view = CalloutView {
            frame_class: frame_class(&self.bloc.text("level")),
            title: self.bloc.html("title"),
            description: self.bloc.rich("description"),
        };

        Ok(view.render_once()?)
    }
}

/// The frame of a level, the one of `info` for a level that is not one.
fn frame_class(level: &str) -> &'static str {
    match level {
        "success" => "border-l-4 border-success-500 bg-success-50 dark:bg-success-900/30 p-6 flex flex-col gap-2",
        "warning" => "border-l-4 border-warning-500 bg-warning-50 dark:bg-warning-900/30 p-6 flex flex-col gap-2",
        "danger" => "border-l-4 border-danger-500 bg-danger-50 dark:bg-danger-900/30 p-6 flex flex-col gap-2",
        _ => "border-l-4 border-info-500 bg-info-50 dark:bg-info-900/30 p-6 flex flex-col gap-2",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let callout = CalloutView {
            frame_class: frame_class("warning"),
            title: "Attention <em>ici</em>".to_owned(),
            description: "<p>Une description.</p>".to_owned(),
        };
        let bare = CalloutView {
            frame_class: frame_class("autre"),
            title: String::new(),
            description: String::new(),
        };

        assert_markup!(callout.render_once().unwrap(), "callout");
        assert_markup!(bare.render_once().unwrap(), "callout-bare");
    }
}
