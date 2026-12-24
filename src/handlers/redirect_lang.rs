use axum::http::StatusCode;
use axum::http::header::LOCATION;
use axum::response::{IntoResponse, Response};
use axum_cms::{CmsElement, CmsException, CmsLocale, CmsScope};
use rust_icu_uloc::ULoc;

use crate::site::DEFAULT_LOCALE;
use crate::tree;

/// Redirects to the first child content matching the browser language, else to the first child.
pub async fn redirect_lang(
    CmsElement(element): CmsElement,
    CmsScope(scope): CmsScope,
    CmsLocale(locale): CmsLocale,
) -> Result<Response, CmsException> {
    let records = scope.entities();
    let locale = locale.unwrap_or_else(|| DEFAULT_LOCALE.to_owned());
    let language = ULoc::try_from(locale.as_str())?.language().unwrap_or_default();
    let children = tree::children(&records, &element).await?;
    let child = children
        .iter()
        .find(|child| child.language_id() == Some(language.as_str()))
        .or(children.first());
    let link = match child {
        Some(child) => child.link(&records).await?,
        None => None,
    };

    Ok(match link {
        Some(link) => (StatusCode::FOUND, [(LOCATION, link.href())]).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    })
}
