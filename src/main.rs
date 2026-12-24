//! The Blackcube starter in Rust: the Blackcube CMS mounted by `axum-cms`, its pages answered by the handlers of
//! `handlers/`, its templates written with Sailfish in `views/`.

mod forms;
mod handlers;
mod helpers;
mod layout;
mod mail;
mod php;
mod site;
mod translator;
mod tree;
mod views;
mod widgets;

use std::env;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum_cms::{Cms, CmsHandlers, CmsOptions, CmsSettings};
use tower_http::services::ServeDir;
use tracing_subscriber::EnvFilter;

use crate::site::{DEFAULT_LOCALE, Site};

/// A message of the contact form holds up to 65535 characters, each one up to twelve bytes once posted.
const BODY_LIMIT: usize = 1024 * 1024;

/// What is logged when `RUST_LOG` asks for nothing: the SQL statements are left out.
const LOG_FILTER: &str = "info,sqlx=warn";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The variables already set win over the ones of the file
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(LOG_FILTER)))
        .init();

    let settings = CmsSettings::default();
    let site = Site::from_env(&settings)?;
    let options = CmsOptions {
        default_locale: Some(DEFAULT_LOCALE.to_owned()),
        excluded_prefixes: vec!["assets/".to_owned()],
        xeo: true,
        md_alternate: true,
        ..CmsOptions::default()
    };
    let handlers = CmsHandlers::<Site>::new()
        .page("landing", handlers::landing)
        .page("page", handlers::page)
        .page("contact", handlers::contact)
        .page("redirect-lang", handlers::redirect_lang)
        .error("not-found", 404, handlers::not_found)
        .error("server-error", 500..=599, handlers::server_error)
        .with_state(site.clone());
    let cms = Cms::from_settings(&settings, options, handlers).await?;

    cms.register_types().await?;

    let router = Router::new()
        .nest_service(site.assets.assets_url(), ServeDir::new(site.assets.assets_path()))
        .nest_service(site.assets.favicon_url(), ServeDir::new(site.assets.favicon_path()))
        .with_state(site);
    let application = cms.mount(router).layer(DefaultBodyLimit::max(BODY_LIMIT));
    let port = env::var("APP_PORT").unwrap_or_else(|_| "3000".to_owned());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?;

    tracing::info!("Starter listening on http://127.0.0.1:{port}");
    axum::serve(listener, application).await?;

    Ok(())
}
