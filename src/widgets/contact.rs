use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

use axum_cms::CSRF_PARAMETER_NAME;

use crate::forms::{ContactField, ContactForm, Form};

/// Contact bloc: the contact form with its CSRF token, or the thanks once the message is gone.
pub struct Contact {
    pub bloc: ElasticReader,
    pub csrf_token: Option<String>,
    /// The fields of the form the visitor sent, with their errors; `None` for the empty form.
    pub fields: Option<ContactFields>,
    pub sent: bool,
}

/// What the view writes of the contact form.
pub struct ContactFields {
    pub name: ContactField,
    pub email: ContactField,
    pub company: ContactField,
    pub message: ContactField,
}

impl ContactFields {
    pub async fn of(form: &Form<'_, ContactForm>) -> Result<ContactFields, CmsException> {
        Ok(ContactFields {
            name: form.field("name").await?,
            email: form.field("email").await?,
            company: form.field("company").await?,
            message: form.field("message").await?,
        })
    }
}

#[derive(TemplateSimple)]
#[template(path = "widgets/contact.stpl")]
struct ContactView<'a> {
    form_label: String,
    description: String,
    csrf_parameter: &'static str,
    csrf_token: Option<&'a str>,
    name: &'a ContactField,
    email: &'a ContactField,
    company: &'a ContactField,
    message: &'a ContactField,
    message_placeholder: String,
    send_label: String,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/contact-sent.stpl")]
struct ContactSentView {
    label: String,
    title: String,
    description: String,
}

impl Contact {
    pub fn new(bloc: ElasticReader) -> Contact {
        Contact {
            bloc,
            csrf_token: None,
            fields: None,
            sent: false,
        }
    }

    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        match self.sent {
            true => self.render_sent(context).await,
            false => self.render_form(context).await,
        }
    }

    async fn render_form(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let empty_fields;
        let fields = match &self.fields {
            Some(fields) => fields,
            None => {
                empty_fields = ContactFields::of(&Form::new(&context.translator)).await?;
                &empty_fields
            }
        };
        let view = ContactView {
            form_label: context.translate("Form", "app-contact").await?,
            description: self.bloc.rich("description"),
            csrf_parameter: CSRF_PARAMETER_NAME,
            csrf_token: self.csrf_token.as_deref(),
            name: &fields.name,
            email: &fields.email,
            company: &fields.company,
            message: &fields.message,
            message_placeholder: context.translate("MessagePlaceholder", "app-contact").await?,
            send_label: context.translate("Send", "app-contact").await?,
        };

        Ok(view.render_once()?)
    }

    async fn render_sent(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let view = ContactSentView {
            label: context.translate("Sent", "app-contact").await?,
            title: self.bloc.html("successTitle"),
            description: self.bloc.rich("successDescription"),
        };

        Ok(view.render_once()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_thanks_of_the_nestjs_starter() {
        let sent = ContactSentView {
            label: "Envoyé".to_owned(),
            title: "Merci <em>beaucoup</em>".to_owned(),
            description: "<p>Nous revenons vers vous.</p>".to_owned(),
        };
        let bare = ContactSentView {
            label: "Sent".to_owned(),
            title: String::new(),
            description: String::new(),
        };

        assert_markup!(sent.render_once().unwrap(), "contact-sent");
        assert_markup!(bare.render_once().unwrap(), "contact-sent-bare");
    }

    #[test]
    fn writes_the_form_of_the_nestjs_starter() {
        let field = |property: &str, label: &str, required: bool, max_length: u64| ContactField {
            error: None,
            id: format!("contactform-{property}"),
            label: label.to_owned(),
            max_length: Some(max_length),
            name: format!("ContactForm[{property}]"),
            required,
            value: None,
        };
        let name = ContactField {
            error: Some("Le nom ne peut pas être vide & l'erreur.".to_owned()),
            ..field("name", "Nom", true, 255)
        };
        let email = ContactField {
            value: Some("jean@example.com".to_owned()),
            ..field("email", "Email", true, 255)
        };
        let company = ContactField {
            value: Some("Acme & <Fils> \"SA\"".to_owned()),
            ..field("company", "Société", false, 255)
        };
        let message = ContactField {
            value: Some("Bonjour, c'est <un> test & rien d'autre".to_owned()),
            ..field("message", "Message", true, 65535)
        };
        let form = ContactView {
            form_label: "Formulaire".to_owned(),
            description: "<p>Une description.</p>".to_owned(),
            csrf_parameter: "_csrf",
            csrf_token: Some("jeton"),
            name: &name,
            email: &email,
            company: &company,
            message: &message,
            message_placeholder: "Votre message…".to_owned(),
            send_label: "Envoyer".to_owned(),
        };

        assert_markup!(form.render_once().unwrap(), "contact");
    }
}
