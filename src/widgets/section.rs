use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// Section bloc: a heading that opens a part of the page.
pub struct Section {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/section.stpl")]
struct SectionView {
    level: i64,
    title: String,
}

impl Section {
    pub async fn render(&self, _context: &WidgetContext) -> Result<String, CmsException> {
        let view = SectionView {
            level: self.bloc.heading_level(),
            title: self.bloc.html("title"),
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
        let section = SectionView {
            level: 3,
            title: "Un <em>titre</em>".to_owned(),
        };
        let bare = SectionView {
            level: 2,
            title: String::new(),
        };

        assert_markup!(section.render_once().unwrap(), "section");
        assert_markup!(bare.render_once().unwrap(), "section-bare");
    }
}
