//! What the layout of a page writes around its view: the CSRF token of the visitor, the SEO tags of the page, then
//! the stylesheets, the favicons and the script of the front.

use std::env;
use std::path::PathBuf;

use axum_cms::CmsException;
use blackcube_ssr::{HtmlTag, XeoInjection};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::php;

const FONTS_URL: &str = "https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:ital,wght@0,300;0,400;0,500;0,600;0,700;0,800;1,400;1,500&family=JetBrains+Mono:wght@400;500;600&display=swap";
const ASSETS_URL: &str = "/assets/app";
const FAVICON_URL: &str = "/assets/favicon";

/// What the layout writes (`views/layouts/main-open.stpl`, `main-close.stpl`).
pub struct Layout {
    /// The scripts written at the end of the body.
    pub body_scripts: Vec<String>,
    /// The tags of the head, after the title.
    pub head_tags: Vec<String>,
    pub html_lang: String,
    pub page_title: String,
}

/// An entry of the catalog the build of the front writes: its hashed script and its hashed stylesheet.
#[derive(Debug, Default, Deserialize)]
struct CatalogEntry {
    css: Option<String>,
    js: Option<String>,
}

/// The static files of the site, under the folder the application is started from: the built front — the catalog the
/// build writes names the hashed script and stylesheet of each entry — and the favicons.
#[derive(Debug, Clone)]
pub struct AssetCatalog {
    root: PathBuf,
}

impl AssetCatalog {
    /// The files under the folder the application is started from.
    pub fn new() -> std::io::Result<AssetCatalog> {
        Ok(AssetCatalog {
            root: env::current_dir()?.join("assets"),
        })
    }

    /// The folder of the built front, served under [`AssetCatalog::assets_url`].
    pub fn assets_path(&self) -> PathBuf {
        self.root.join("app").join("dist-vite")
    }

    pub fn assets_url(&self) -> &'static str {
        ASSETS_URL
    }

    /// The folder of the favicons, served under [`AssetCatalog::favicon_url`].
    pub fn favicon_path(&self) -> PathBuf {
        self.root.join("favicon")
    }

    pub fn favicon_url(&self) -> &'static str {
        FAVICON_URL
    }

    /// The entry of a name in the catalog, an entry without files when the catalog has none of that name.
    async fn entry(&self, name: &str) -> Result<CatalogEntry, CmsException> {
        let catalog = tokio::fs::read(self.assets_path().join("assets-catalog.json")).await?;
        let mut entries: Map<String, Value> = serde_json::from_slice(&catalog)?;

        Ok(match entries.remove(name) {
            Some(entry) => serde_json::from_value(entry)?,
            None => CatalogEntry::default(),
        })
    }
}

impl Layout {
    /// * `xeo` — the SEO data of the page, `None` for a page without them
    /// * `csrf_token` — the token of the visitor, read by the scripts of the front
    pub async fn build(
        assets: &AssetCatalog,
        xeo: Option<&XeoInjection>,
        csrf_token: &str,
    ) -> Result<Layout, CmsException> {
        let entry = assets.entry("app").await?;
        let assets_url = assets.assets_url();
        let favicon_url = assets.favicon_url();
        let base_url = format!("{assets_url}/");
        let mut head_tags = vec![tag(
            "meta",
            vec![("name", "csrf".to_owned()), ("content", csrf_token.to_owned())],
        )];

        if let Some(xeo) = xeo {
            head_tags.extend(xeo.meta_tags());
            head_tags.extend(xeo.link_tags());
        }

        head_tags.push(link("stylesheet", FONTS_URL.to_owned(), vec![]));
        head_tags.push(link("preconnect", "https://fonts.googleapis.com".to_owned(), vec![]));
        head_tags.push(link(
            "preconnect",
            "https://fonts.gstatic.com".to_owned(),
            vec![("crossorigin", "crossorigin".to_owned())],
        ));
        if let Some(css) = &entry.css {
            head_tags.push(link("stylesheet", format!("{assets_url}/{css}"), vec![]));
        }
        head_tags.push(link(
            "icon",
            format!("{favicon_url}/favicon-96x96.png"),
            vec![("type", "image/png".to_owned()), ("sizes", "96x96".to_owned())],
        ));
        head_tags.push(link(
            "apple-touch-icon",
            format!("{favicon_url}/apple-touch-icon.png"),
            vec![("sizes", "180x180".to_owned())],
        ));
        head_tags.push(link("shortcut icon", format!("{favicon_url}/favicon.ico"), vec![]));

        if let Some(xeo) = xeo {
            head_tags.extend(xeo.json_ld_scripts());
        }
        head_tags.push(script(
            vec![],
            format!("var webpackBaseUrl = {};", php::json_encode(&Value::String(base_url))),
        ));

        Ok(Layout {
            body_scripts: entry
                .js
                .iter()
                .map(|js| {
                    script(
                        vec![
                            ("src", format!("{assets_url}/{js}")),
                            ("type", "module".to_owned()),
                            ("defer", String::new()),
                        ],
                        String::new(),
                    )
                    .to_string()
                })
                .collect(),
            head_tags: head_tags.iter().map(ToString::to_string).collect(),
            html_lang: xeo.and_then(XeoInjection::language_id).unwrap_or("en").to_owned(),
            page_title: xeo.and_then(XeoInjection::title).unwrap_or_default().to_owned(),
        })
    }
}

/// A tag that holds nothing.
fn tag(name: &'static str, attributes: Vec<(&'static str, String)>) -> HtmlTag {
    HtmlTag {
        key: String::new(),
        name,
        attributes,
        content: None,
    }
}

fn link(rel: &str, href: String, mut attributes: Vec<(&'static str, String)>) -> HtmlTag {
    attributes.splice(0..0, [("rel", rel.to_owned()), ("href", href)]);

    tag("link", attributes)
}

fn script(attributes: Vec<(&'static str, String)>, content: String) -> HtmlTag {
    HtmlTag {
        key: String::new(),
        name: "script",
        attributes,
        content: Some(content),
    }
}
