use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;

/// Stat bloc: a figure and what it measures.
pub struct Stat {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/stat.stpl")]
struct StatView {
    title: String,
    description: String,
}

impl Stat {
    pub async fn render(&self, _context: &WidgetContext) -> Result<String, CmsException> {
        let view = StatView {
            title: self.bloc.html("title"),
            description: self.bloc.html("description"),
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
        let stat = StatView {
            title: "<strong>42</strong>".to_owned(),
            description: "projets livrés".to_owned(),
        };
        let bare = StatView {
            title: String::new(),
            description: String::new(),
        };

        assert_markup!(stat.render_once().unwrap(), "stat");
        assert_markup!(bare.render_once().unwrap(), "stat-bare");
    }
}
