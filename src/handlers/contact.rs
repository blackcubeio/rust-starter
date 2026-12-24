use axum::body::Bytes;
use axum::http::Method;
use axum::response::Html;
use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::landing::LandingTemplate;
use super::{Page, PageRequest};
use crate::forms::{Contact, ContactForm, Form};
use crate::mail::{Mail, MailContent};
use crate::site::Site;
use crate::widgets::{ContactFields, Widget};

/// Contact page handler: the page and its form, whose message goes by mail.
pub async fn contact(method: Method, request: PageRequest, body: Bytes) -> Result<Html<String>, CmsException> {
    let site = request.site.clone();
    let mut page = Page::open(request).await?;
    let (sent, fields) = {
        let mut contact_form: Form<'_, ContactForm> = Form::new(&page.context.translator);
        let sent = method == Method::POST && receive(&site, &mut contact_form, &body).await?;

        (sent, ContactFields::of(&contact_form).await?)
    };
    let csrf_token = page.csrf_token().to_owned();
    let mut fields = Some(fields);

    for bloc in &mut page.blocs {
        if let Widget::Contact(contact_bloc) = bloc {
            contact_bloc.fields = fields.take();
            contact_bloc.sent = sent;
            contact_bloc.csrf_token = Some(csrf_token.clone());
        }
    }

    let view = LandingTemplate {
        page: page.render("").await?,
    };

    Ok(Html(view.render_once()?))
}

/// Returns whether the message is gone.
async fn receive(site: &Site, contact_form: &mut Form<'_, ContactForm>, body: &[u8]) -> Result<bool, CmsException> {
    let fields: Vec<(String, String)> = serde_urlencoded::from_bytes(body).unwrap_or_default();
    let mut sent = false;

    if contact_form.load(&fields)? && contact_form.validate().await? {
        sent = send_mail(site, &contact_form.model.contact()).await;
    }

    Ok(sent)
}

/// The mail goes to the owner of the site, the answer to the visitor.
///
/// Returns `false` when the mail could not be sent: the form is shown again.
async fn send_mail(site: &Site, contact: &Contact) -> bool {
    let sending = match MailContent::contact(contact) {
        Ok(content) => {
            let mail = Mail {
                to: &site.mail_recipient,
                reply_to: Some(&contact.email),
                template: "contact",
                content,
            };

            site.mailer.send(mail).await
        }
        Err(error) => Err(error.into()),
    };

    if let Err(error) = &sending {
        tracing::error!("[Contact] mail not sent: {error}");
    }

    sending.is_ok()
}
