//! The forms of the site: a form is a model whose properties carry the rules of `validator`.

mod contact_form;
mod form;

pub use contact_form::{Contact, ContactForm};
pub use form::{ContactField, Form};
