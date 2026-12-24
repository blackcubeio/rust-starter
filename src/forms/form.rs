use std::collections::HashMap;

use formatjs_icu_messageformat::{IcuMessageFormat, Value as MessageValue};
use sea_orm::DbErr;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use thiserror::Error;
use validator::{Validate, ValidationErrors};

use crate::translator::Translator;

/// The category of the translations of the messages of the rules: the one the Yii starter reads.
const MESSAGE_CATEGORY: &str = "app-validators";
/// A value no property accepts: longer than what a request may carry.
const OVERLONG: usize = 1024 * 1024 + 1;

/// What stops a form from telling its errors.
#[derive(Debug, Error)]
pub enum FormError {
    #[error(transparent)]
    Translation(#[from] DbErr),
    #[error("The message \"{0}\" is not one ICU formats: {1}")]
    Message(String, String),
    #[error(transparent)]
    Model(#[from] serde_json::Error),
}

/// A field of a form, as its view writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactField {
    pub error: Option<String>,
    pub id: String,
    pub label: String,
    /// `None` without a limit.
    pub max_length: Option<u64>,
    pub name: String,
    pub required: bool,
    /// `None` for a field left empty.
    pub value: Option<String>,
}

/// What the rules of a model say of its properties: `validator` does not list them, the model is asked once what it
/// refuses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormRules {
    max_lengths: HashMap<String, u64>,
    required: Vec<String>,
}

impl FormRules {
    /// The rules of a model: a property is required when the empty model breaks its rule `required`, and limited to
    /// the length its rule `length` names when a value too long for any property breaks it.
    pub fn of<M: FormModel>() -> Result<FormRules, serde_json::Error> {
        let empty = M::default();
        let properties = property_names(&empty)?;
        let overlong: Map<String, Value> = properties
            .iter()
            .map(|property| (property.clone(), Value::String("x".repeat(OVERLONG))))
            .collect();
        let overlong: M = serde_json::from_value(Value::Object(overlong))?;
        let mut rules = FormRules::default();

        if let Err(errors) = empty.validate() {
            rules.required = broken(&errors, M::REQUIRED).into_keys().collect();
        }
        if let Err(errors) = overlong.validate() {
            rules.max_lengths = broken(&errors, M::LENGTH)
                .into_iter()
                .filter_map(|(property, parameters)| Some((property, parameters.get("max")?.as_u64()?)))
                .collect();
        }

        Ok(rules)
    }

    pub fn max_length(&self, property: &str) -> Option<u64> {
        self.max_lengths.get(property).copied()
    }

    pub fn is_required(&self, property: &str) -> bool {
        self.required.iter().any(|required| required == property)
    }
}

/// The model of a form: its properties carry the rules of `validator`, the model names its form and its labels.
pub trait FormModel: Validate + Default + Serialize + DeserializeOwned {
    /// The name of the form in the body of a request: `<FORM_NAME>[<property>]`.
    const FORM_NAME: &'static str;
    /// The category of the translations of the labels.
    const LABEL_CATEGORY: &'static str;
    /// The code of the rule that refuses a blank value.
    const REQUIRED: &'static str = "required";
    /// The code of the rule that limits the length of a value.
    const LENGTH: &'static str = "length";
    /// The codes of the rules in the order they are checked: `validator` tells every rule a value breaks, in no order.
    const RULES: &'static [&'static str] = &["required", "email", "length"];

    /// The label of a property, before its translation.
    fn label(property: &str) -> &'static str;

    /// The message of a rule, by its code: the key of its translation in the category `app-validators`.
    fn message(code: &str) -> &'static str;

    /// The rules of the model, read once ([`FormRules::of`]).
    fn rules() -> &'static FormRules;
}

/// A form: its model filled from a request, validated, and what its view needs — its names, its labels and its errors
/// in the language of the visitor.
pub struct Form<'a, M: FormModel> {
    pub model: M,
    errors: HashMap<String, String>,
    translator: &'a Translator,
}

impl<'a, M: FormModel> Form<'a, M> {
    pub fn new(translator: &'a Translator) -> Form<'a, M> {
        Form {
            model: M::default(),
            errors: HashMap::new(),
            translator,
        }
    }

    pub fn error(&self, property: &str) -> Option<&str> {
        self.errors.get(property).map(String::as_str)
    }

    pub fn input_id(&self, property: &str) -> String {
        format!("{}-{property}", M::FORM_NAME.to_lowercase())
    }

    pub fn input_name(&self, property: &str) -> String {
        format!("{}[{property}]", M::FORM_NAME)
    }

    pub async fn property_label(&self, property: &str) -> Result<String, FormError> {
        Ok(self.translator.translate(M::label(property), M::LABEL_CATEGORY).await?)
    }

    pub fn value(&self, property: &str) -> Result<String, FormError> {
        let values = serde_json::to_value(&self.model)?;

        Ok(values
            .get(property)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned())
    }

    /// Fills the model from the body of a request, the blanks around the values left out. What is not a property of the
    /// model is left aside.
    ///
    /// Returns whether the body carries the form.
    pub fn load(&mut self, body: &[(String, String)]) -> Result<bool, FormError> {
        let prefix = format!("{}[", M::FORM_NAME);
        let sent: Vec<(&str, &str)> = body
            .iter()
            .filter_map(|(name, value)| Some((name.strip_prefix(&prefix)?.strip_suffix(']')?, value.as_str())))
            .collect();
        let mut values = match serde_json::to_value(&self.model)? {
            Value::Object(values) => values,
            _ => Map::new(),
        };

        for (property, value) in &sent {
            if let Some(known) = values.get_mut(*property) {
                *known = Value::String(value.trim().to_owned());
            }
        }
        self.model = serde_json::from_value(Value::Object(values))?;

        Ok(sent.is_empty() == false)
    }

    /// Checks every property and keeps one error for each: the one of the first rule it breaks, in the order the model
    /// checks its rules ([`FormModel::RULES`]).
    pub async fn validate(&mut self) -> Result<bool, FormError> {
        let validation = self.model.validate();

        self.errors.clear();
        if let Err(errors) = &validation {
            for (property, property_errors) in errors.field_errors() {
                let first = M::RULES
                    .iter()
                    .find_map(|code| property_errors.iter().find(|error| error.code == *code))
                    .or(property_errors.first());

                if let Some(first) = first {
                    let error = self.format_error(&property, first.code.as_ref()).await?;

                    self.errors.insert(property.to_string(), error);
                }
            }
        }

        Ok(validation.is_ok())
    }

    /// What the view writes for a property: its label, its value, its rules and its error.
    pub async fn field(&self, property: &str) -> Result<ContactField, FormError> {
        let error = self.error(property).map(str::to_owned);
        let id = self.input_id(property);
        let label = self.property_label(property).await?;
        let required = M::rules().is_required(property);

        Ok(ContactField {
            error,
            id,
            label,
            max_length: M::rules().max_length(property),
            name: self.input_name(property),
            required,
            value: Some(self.value(property)?).filter(|value| value.is_empty() == false),
        })
    }

    /// The message of a rule in the language of the form, its placeholders filled the way ICU fills them.
    async fn format_error(&self, property: &str, code: &str) -> Result<String, FormError> {
        let message = M::message(code);
        let translation = self.translator.translate(message, MESSAGE_CATEGORY).await?;
        let label = self.property_label(property).await?;
        let mut values = HashMap::from([
            ("Property".to_owned(), MessageValue::from(capitalize(&label))),
            ("property".to_owned(), MessageValue::from(label)),
        ]);

        if let Some(max_length) = M::rules().max_length(property) {
            values.insert("max".to_owned(), MessageValue::from(max_length as i64));
        }

        IcuMessageFormat::try_new(&translation)
            .and_then(|format| format.format_to_string(self.translator.locale(), &values))
            .map_err(|error| FormError::Message(translation.clone(), error.to_string()))
    }
}

fn capitalize(label: &str) -> String {
    let mut characters = label.chars();

    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

fn property_names(model: &impl Serialize) -> Result<Vec<String>, serde_json::Error> {
    Ok(match serde_json::to_value(model)? {
        Value::Object(values) => values.keys().cloned().collect(),
        _ => Vec::new(),
    })
}

/// The properties that break a rule, with the parameters of the rule.
fn broken(errors: &ValidationErrors, code: &str) -> HashMap<String, HashMap<String, Value>> {
    errors
        .field_errors()
        .into_iter()
        .filter_map(|(property, property_errors)| {
            let error = property_errors.iter().find(|error| error.code == code)?;
            let parameters = error
                .params
                .iter()
                .map(|(name, value)| (name.to_string(), value.clone()))
                .collect();

            Some((property.to_string(), parameters))
        })
        .collect()
}
