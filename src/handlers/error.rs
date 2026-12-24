use axum::http::{Method, StatusCode};
use axum::response::Html;
use axum_cms::CmsException;
use chrono::Utc;
use sailfish::TemplateSimple;

use super::{Page, PageRequest, PageView};
use crate::views::*;
use crate::widgets::Widget;

#[derive(TemplateSimple)]
#[template(path = "not-found/index.stpl")]
struct NotFoundTemplate {
    page: PageView,
    has_error_bloc: bool,
    path: String,
}

#[derive(TemplateSimple)]
#[template(path = "server-error/index.stpl")]
struct ServerErrorTemplate {
    page: PageView,
    has_error_bloc: bool,
    timestamp: String,
}

/// 404 error handler.
pub async fn not_found(request: PageRequest) -> Result<Html<String>, CmsException> {
    let path = request.uri.path.clone();
    let mut page = Page::open(request).await?;
    let view = NotFoundTemplate {
        has_error_bloc: set_error(&mut page, StatusCode::NOT_FOUND, &path, None),
        page: page.render("").await?,
        path,
    };

    Ok(Html(view.render_once()?))
}

/// 5xx error handler. The error goes to the log; the page details it in debug only.
pub async fn server_error(
    method: Method,
    exception: Option<CmsException>,
    request: PageRequest,
) -> Result<Html<String>, CmsException> {
    let uri = &request.uri;

    if let Some(exception) = &exception {
        tracing::error!(
            "[ServerError] {} — {method} {}://{}{}",
            exception.message(),
            uri.scheme,
            uri.hostname,
            uri.path
        );
    }

    let path = uri.path.clone();
    let detailed_exception = exception.filter(|_| request.site.debug);
    let mut page = Page::open(request).await?;
    let view = ServerErrorTemplate {
        has_error_bloc: set_error(&mut page, StatusCode::INTERNAL_SERVER_ERROR, &path, detailed_exception),
        page: page.render("").await?,
        timestamp: Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string(),
    };

    Ok(Html(view.render_once()?))
}

/// Tells the error to the Error blocs of the page; a page without one gets the default text of its view.
///
/// * `exception` — the error to detail, `None` to keep it from the visitor
///
/// Returns whether the page has an Error bloc.
fn set_error(page: &mut Page, http_code: StatusCode, path: &str, exception: Option<CmsException>) -> bool {
    let mut has_error_bloc = false;

    for bloc in &mut page.blocs {
        if let Widget::ErrorBloc(error_bloc) = bloc {
            error_bloc.http_code = Some(http_code);
            error_bloc.path = path.to_owned();
            error_bloc.exception = exception.clone();
            has_error_bloc = true;
        }
    }

    has_error_bloc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;
    use crate::handlers::page::sample_view;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let not_found = NotFoundTemplate {
            page: sample_view(),
            has_error_bloc: false,
            path: "/fr/absente?a=<b>".to_owned(),
        };
        let server_error = |has_error_bloc: bool| ServerErrorTemplate {
            page: sample_view(),
            has_error_bloc,
            timestamp: "2026-12-24 16:36:02 UTC".to_owned(),
        };

        assert_markup!(not_found.render_once().unwrap(), "not-found");
        assert_markup!(server_error(false).render_once().unwrap(), "server-error");
        assert_markup!(server_error(true).render_once().unwrap(), "server-error-bloc");
    }
}
