//! The widgets of the site: a widget reads its bloc, or its element, and gives its values to its template, in
//! `views/widgets/<name>.stpl`.

mod callout;
mod code;
mod contact;
mod content;
mod cta;
mod error_bloc;
mod faq;
mod faqs;
mod feature;
mod features;
mod footer;
mod header;
mod hero;
mod image;
mod images;
mod media;
mod navigation;
mod prev_next;
mod section;
mod sidebar;
mod stat;
mod stats;

use std::sync::Arc;

use axum_cms::CmsException;
use blackcube_dcore::{ElasticRecord, ElasticSchemas, Records};

pub use callout::Callout;
pub use code::Code;
pub use contact::{Contact, ContactFields};
pub use content::Content;
pub use cta::Cta;
pub use error_bloc::ErrorBloc;
pub use faq::Faq;
pub use faqs::Faqs;
pub use feature::Feature;
pub use features::Features;
pub use footer::Footer;
pub use header::Header;
pub use hero::Hero;
pub use image::Image;
pub use images::Images;
pub use media::Media;
pub use prev_next::PrevNext;
pub use section::Section;
pub use sidebar::Sidebar;
pub use stat::Stat;
pub use stats::Stats;

use crate::helpers::ElasticReader;
use crate::translator::Translator;

/// What a widget is given by the handler that renders it.
pub struct WidgetContext {
    /// The language of the request.
    pub locale: String,
    /// The records a visitor sees.
    pub records: Records,
    pub schemas: Arc<ElasticSchemas>,
    /// The texts of the interface.
    pub translator: Translator,
}

impl WidgetContext {
    /// The properties of an element or of a bloc.
    pub fn read(&self, record: &impl ElasticRecord) -> ElasticReader {
        ElasticReader::new(&self.schemas, record)
    }

    /// A text of the interface in the language of the request.
    pub async fn translate(&self, id: &str, category: &str) -> Result<String, CmsException> {
        Ok(self.translator.translate(id, category).await?)
    }
}

/// The widget of a bloc, of a group of blocs, or of the hero of a page.
pub enum Widget {
    Callout(Callout),
    Code(Code),
    Contact(Box<Contact>),
    Content(Content),
    Cta(Cta),
    ErrorBloc(ErrorBloc),
    Faq(Faq),
    Faqs(Faqs),
    Feature(Feature),
    Features(Features),
    Hero(Hero),
    Image(Image),
    Images(Images),
    Media(Media),
    Section(Section),
    Stat(Stat),
    Stats(Stats),
}

impl Widget {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        match self {
            Widget::Callout(widget) => widget.render(context).await,
            Widget::Code(widget) => widget.render(context).await,
            Widget::Contact(widget) => widget.render(context).await,
            Widget::Content(widget) => widget.render(context).await,
            Widget::Cta(widget) => widget.render(context).await,
            Widget::ErrorBloc(widget) => widget.render(context).await,
            Widget::Faq(widget) => widget.render(context).await,
            Widget::Faqs(widget) => widget.render(context).await,
            Widget::Feature(widget) => widget.render(context).await,
            Widget::Features(widget) => widget.render(context).await,
            Widget::Hero(widget) => widget.render(context).await,
            Widget::Image(widget) => widget.render(context).await,
            Widget::Images(widget) => widget.render(context).await,
            Widget::Media(widget) => widget.render(context).await,
            Widget::Section(widget) => widget.render(context).await,
            Widget::Stat(widget) => widget.render(context).await,
            Widget::Stats(widget) => widget.render(context).await,
        }
    }
}
