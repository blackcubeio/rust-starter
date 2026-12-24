use std::env;
use std::sync::LazyLock;

use axum_cms::CmsSettings;
use missive::providers::MailjetMailer;
use missive::{Address, Email, MailError, Mailer as _};
use regex::Regex;
use sailfish::{RenderError, TemplateSimple};
use thiserror::Error;

use crate::forms::Contact;

/// `Name <address>`, the name quoted or not. Anything else is an address alone.
static NAMED_ADDRESS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s*"?([^"<]*?)"?\s*<([^<>]+)>\s*$"#).expect("a valid pattern"));

/// What stops a mail from going.
#[derive(Debug, Error)]
pub enum MailerError {
    #[error("No recipient for the mail \"{0}\"")]
    NoRecipient(&'static str),
    #[error(transparent)]
    Template(#[from] RenderError),
    #[error(transparent)]
    Mailjet(#[from] MailError),
}

/// The subject and the two parts of a mail, as its templates write them.
pub struct MailContent {
    pub subject: String,
    pub html: String,
    pub text: String,
}

/// A mail to send: the templates of `views/emails/<locale>/<template>.*.stpl` already written.
pub struct Mail<'a> {
    pub to: &'a str,
    /// Where the answers go, when it is not the sender.
    pub reply_to: Option<&'a str>,
    /// The name of the templates, for the log.
    pub template: &'static str,
    pub content: MailContent,
}

#[derive(TemplateSimple)]
#[template(path = "emails/fr/contact.subject.stpl")]
struct ContactSubject;

#[derive(TemplateSimple)]
#[template(path = "emails/fr/contact.html.stpl")]
struct ContactHtml<'a> {
    contact: &'a Contact,
}

#[derive(TemplateSimple)]
#[template(path = "emails/fr/contact.text.stpl")]
struct ContactText<'a> {
    contact: &'a Contact,
}

impl MailContent {
    /// The mail of the contact form: the HTML part has its values escaped, the subject and the text part have not.
    pub fn contact(contact: &Contact) -> Result<MailContent, RenderError> {
        Ok(MailContent {
            subject: ContactSubject.render_once()?.trim().to_owned(),
            html: ContactHtml { contact }.render_once()?,
            text: ContactText { contact }.render_once()?,
        })
    }
}

/// The mails of the site, sent by the API of Mailjet, under the environment names of the Yii starter: `MAILJET_ENABLED`,
/// `MAILJET_API_KEY`, `MAILJET_API_SECRET` and `MAILJET_FROM`.
pub struct Mailer {
    /// `None` when Mailjet is not enabled: a mail is logged instead of sent.
    client: Option<MailjetMailer>,
    from: String,
}

impl Mailer {
    pub fn from_env() -> Mailer {
        let api_key = env::var("MAILJET_API_KEY").unwrap_or_default();
        let api_secret = env::var("MAILJET_API_SECRET").unwrap_or_default();

        Mailer {
            client: CmsSettings::is_enabled("MAILJET_ENABLED").then(|| MailjetMailer::new(api_key, api_secret)),
            from: env::var("MAILJET_FROM").unwrap_or_default(),
        }
    }

    /// Sends a mail. A mail Mailjet does not take is logged as an error, and returned.
    pub async fn send(&self, mail: Mail<'_>) -> Result<(), MailerError> {
        match (&self.client, mail.to.trim().is_empty()) {
            (_, true) => Err(MailerError::NoRecipient(mail.template)),
            (Some(client), false) => self.deliver(client, &mail).await,
            (None, false) => {
                let answers = match mail.reply_to {
                    Some(reply_to) => format!(", answers to {}", address(reply_to).email()),
                    None => String::new(),
                };

                tracing::warn!(
                    "Mailjet disabled, \"{}\" not sent to {}{answers} — {}\n{}",
                    mail.template,
                    address(mail.to).email(),
                    mail.content.subject,
                    mail.content.text
                );

                Ok(())
            }
        }
    }

    async fn deliver(&self, client: &MailjetMailer, mail: &Mail<'_>) -> Result<(), MailerError> {
        let mut email = Email::new()
            .from(address(&self.from))
            .to(address(mail.to))
            .subject(&mail.content.subject)
            .text_body(&mail.content.text)
            .html_body(&mail.content.html);

        if let Some(reply_to) = mail.reply_to {
            email = email.reply_to(address(reply_to));
        }

        let delivery = client.deliver(&email).await;

        if let Err(error) = &delivery {
            tracing::error!("Mailjet did not take \"{}\": {error}", mail.template);
        }

        Ok(delivery.map(|_| ())?)
    }
}

/// A recipient as Mailjet takes it: `Acme <contact@example.org>` has a name, `contact@example.org` has none.
/// The address itself is not checked here: Mailjet refuses the ones it does not take.
fn address(value: &str) -> Address {
    match NAMED_ADDRESS.captures(value) {
        Some(named) if named[1].is_empty() == false => Address::with_name(&named[1], named[2].trim()),
        Some(named) => Address::new(named[2].trim()),
        None => Address::new(value.trim()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_named_address() {
        assert_eq!(
            address("Blackcube <contact@example.org>"),
            Address::with_name("Blackcube", "contact@example.org")
        );
        assert_eq!(
            address("\"Blackcube\" <contact@example.org>"),
            Address::with_name("Blackcube", "contact@example.org")
        );
        assert_eq!(address(" contact@example.org "), Address::new("contact@example.org"));
    }
}
