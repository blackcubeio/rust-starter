//! The handlers of the pages of the CMS: a page is opened from its element, completed by its handler, then rendered.

mod contact;
mod error;
mod landing;
mod page;
mod redirect_lang;

pub use contact::contact;
pub use error::{not_found, server_error};
pub use landing::landing;
pub use page::{Page, PageRequest, PageView, page};
pub use redirect_lang::redirect_lang;
