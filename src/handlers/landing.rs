use axum::response::Html;
use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::{Page, PageRequest, PageView};
use crate::views::encode;

#[derive(TemplateSimple)]
#[template(path = "landing/index.stpl")]
pub(super) struct LandingTemplate {
    pub page: PageView,
}

/// Landing page handler: the hero and the blocs on the whole width.
pub async fn landing(request: PageRequest) -> Result<Html<String>, CmsException> {
    let page = Page::open(request).await?;
    let view = LandingTemplate {
        page: page.render("").await?,
    };

    Ok(Html(view.render_once()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;
    use crate::handlers::page::sample_view;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let landing = LandingTemplate { page: sample_view() };

        assert_markup!(landing.render_once().unwrap(), "landing");
    }
}
