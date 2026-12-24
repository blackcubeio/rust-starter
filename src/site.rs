use std::ops::Deref;
use std::sync::Arc;

use axum_cms::CmsSettings;

use crate::layout::AssetCatalog;
use crate::mail::Mailer;

/// The language of a visitor who asks for none the site is written in, `llms.txt` included.
pub const DEFAULT_LOCALE: &str = "en";

/// What the handlers of the site share.
pub struct SiteState {
    pub assets: AssetCatalog,
    /// Whether an error page details its error.
    pub debug: bool,
    pub mailer: Mailer,
    /// Who receives the messages of the contact form (`MAILJET_TO`).
    pub mail_recipient: String,
    /// The prefix of the tables of the CMS, the ones of the translations included.
    pub table_prefix: String,
}

/// The state of the application, given to its handlers.
#[derive(Clone)]
pub struct Site(Arc<SiteState>);

impl Site {
    /// The state the environment describes.
    pub fn from_env(settings: &CmsSettings) -> Result<Site, Box<dyn std::error::Error>> {
        Ok(Site(Arc::new(SiteState {
            assets: AssetCatalog::new()?,
            debug: CmsSettings::is_debug(),
            mailer: Mailer::from_env(),
            mail_recipient: std::env::var("MAILJET_TO").unwrap_or_default(),
            table_prefix: settings.table_prefix(),
        })))
    }
}

impl Deref for Site {
    type Target = SiteState;

    fn deref(&self) -> &SiteState {
        &self.0
    }
}
