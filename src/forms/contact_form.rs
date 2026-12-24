use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

use super::form::{FormModel, FormRules};

/// Contact form: name, email, optional company and message.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Validate)]
#[serde(default)]
pub struct ContactForm {
    #[validate(custom(function = "not_blank"), length(max = 255))]
    pub name: String,
    #[validate(custom(function = "not_blank"), email, length(max = 255))]
    pub email: String,
    #[validate(length(max = 255))]
    pub company: String,
    #[validate(custom(function = "not_blank"), length(max = 65535))]
    pub message: String,
}

/// What a visitor sends with the contact form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contact {
    pub company: String,
    pub email: String,
    pub message: String,
    pub name: String,
}

impl ContactForm {
    pub fn contact(&self) -> Contact {
        Contact {
            company: self.company.clone(),
            email: self.email.clone(),
            message: self.message.clone(),
            name: self.name.clone(),
        }
    }
}

impl FormModel for ContactForm {
    const FORM_NAME: &'static str = "ContactForm";
    const LABEL_CATEGORY: &'static str = "app-contact";

    fn label(property: &str) -> &'static str {
        match property {
            "name" => "Name",
            "email" => "Email",
            "company" => "Company",
            "message" => "Message",
            _ => "",
        }
    }

    fn message(code: &str) -> &'static str {
        match code {
            "email" => "{Property} is not a valid email address.",
            "length" => {
                "{Property} must contain at most {max, number} {max, plural, one{character} other{characters}}."
            }
            _ => "{Property} cannot be blank.",
        }
    }

    fn rules() -> &'static FormRules {
        static RULES: OnceLock<FormRules> = OnceLock::new();

        RULES.get_or_init(|| FormRules::of::<ContactForm>().unwrap_or_default())
    }
}

fn not_blank(value: &str) -> Result<(), ValidationError> {
    match value.is_empty() {
        true => Err(ValidationError::new(ContactForm::REQUIRED)),
        false => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_rules_of_its_properties() {
        let rules = ContactForm::rules();

        assert_eq!(
            ["name", "email", "company", "message"].map(|property| rules.is_required(property)),
            [true, true, false, true]
        );
        assert_eq!(
            ["name", "email", "company", "message"].map(|property| rules.max_length(property)),
            [Some(255), Some(255), Some(255), Some(65535)]
        );
    }

    #[test]
    fn tells_the_rules_a_property_breaks() {
        let codes = |form: ContactForm, property: &str| -> Vec<String> {
            let errors = form.validate().err().unwrap_or_default();
            let mut codes: Vec<String> = errors
                .field_errors()
                .get(property)
                .map(|property_errors| property_errors.iter().map(|error| error.code.to_string()).collect())
                .unwrap_or_default();

            codes.sort();
            codes
        };
        let wrong = ContactForm {
            email: "not an address".to_owned(),
            ..ContactForm::default()
        };

        assert_eq!(codes(ContactForm::default(), "email"), ["email", "required"]);
        assert_eq!(codes(ContactForm::default(), "company"), Vec::<String>::new());
        assert_eq!(codes(wrong, "email"), ["email"]);
    }
}
