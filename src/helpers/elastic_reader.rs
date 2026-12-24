use axum_cms::CmsException;
use blackcube_dcore::{Elastic, ElasticRecord, ElasticSchemas};
use blackcube_php_compat::php_integer;
use blackcube_ssr::quill::{self, Cleaning};
use serde_json::Value;

use crate::php;
use crate::views::Link;
use crate::widgets::WidgetContext;

/// Reads the properties of an element or a bloc the way the views of the Yii starter do: a missing property has its
/// fallback, and a value PHP takes as empty (`''`, `'0'`, `null`) is not written.
#[derive(Debug, Clone)]
pub struct ElasticReader {
    elastic: Elastic,
    schema_id: Option<i64>,
}

impl ElasticReader {
    pub fn new(schemas: &ElasticSchemas, record: &impl ElasticRecord) -> ElasticReader {
        ElasticReader {
            elastic: schemas.read(record),
            schema_id: record.schema_id(),
        }
    }

    /// A property among the values it accepts, the fallback for anything else.
    pub fn choice(&self, name: &str, values: &[&str], fallback: &str) -> String {
        let value = self.text_or(name, fallback);

        match values.contains(&value.as_str()) {
            true => value,
            false => fallback.to_owned(),
        }
    }

    /// Whether a property has a value PHP takes as not empty.
    pub fn flag(&self, name: &str) -> bool {
        php::is_truthy(self.elastic.get(name))
    }

    /// The level of a heading, kept between 2 and 6.
    pub fn heading_level(&self) -> i64 {
        self.integer("level", 2).clamp(2, 6)
    }

    /// A property holding HTML, written as it is; empty when PHP takes it as empty.
    pub fn html(&self, name: &str) -> String {
        match self.flag(name) {
            true => self.text(name),
            false => String::new(),
        }
    }

    /// The address of an image scaled to a width, empty without an image.
    pub async fn image(&self, context: &WidgetContext, name: &str, width: u32) -> Result<String, CmsException> {
        let image_url = match self.flag(name) {
            true => context.records.scope().file_url(&self.text(name), Some(width)).await?,
            false => None,
        };

        Ok(image_url.unwrap_or_default())
    }

    pub fn integer(&self, name: &str, fallback: i64) -> i64 {
        match self.elastic.get(name) {
            Some(Value::String(text)) => php_integer(text.as_str()),
            Some(Value::Bool(boolean)) => php_integer(*boolean),
            Some(Value::Number(number)) => match number.as_i64() {
                Some(integer) => integer,
                None => php_integer(number.as_f64().unwrap_or_default()),
            },
            Some(_) => 1,
            None => fallback,
        }
    }

    /// The link whose properties start with a prefix: `secondary` reads `secondaryLabel`, `secondaryRoute` and
    /// `secondaryUrl`, no prefix `label`, `route` and `url`.
    ///
    /// * `label` — the label of a link that has none of its own
    ///
    /// Returns `None` without a label or without an address.
    pub async fn link(
        &self,
        context: &WidgetContext,
        prefix: &str,
        label: Option<&str>,
    ) -> Result<Option<Link>, CmsException> {
        let label = match label {
            Some(label) => label.to_owned(),
            None => self.html(&prefixed(prefix, "label")),
        };
        let route = self.elastic.text(&prefixed(prefix, "route"));
        let address = self.elastic.text(&prefixed(prefix, "url"));
        let url = context
            .records
            .first_url(&[route.as_deref(), address.as_deref()])
            .await?
            .unwrap_or_default();

        Ok((label.is_empty() == false && php::is_filled(&url)).then_some(Link { label, url }))
    }

    /// A property holding rich text, cleaned as the editor of the CMS writes it.
    pub fn rich(&self, name: &str) -> String {
        let html = self.html(name);

        match html.is_empty() {
            true => html,
            false => quill::clean_html(&html, Cleaning::default()),
        }
    }

    /// The id of the elastic schema of the model.
    pub fn schema_id(&self) -> Option<i64> {
        self.schema_id
    }

    /// The markup of an icon with these classes, empty without an icon.
    pub async fn svg(&self, context: &WidgetContext, name: &str, css_class: &str) -> Result<String, CmsException> {
        Ok(match self.flag(name) {
            true => {
                let cache_file = context.records.scope().dcore().cache_file()?;

                cache_file
                    .from(&self.text(name))
                    .svg(&[("class", css_class)], true)
                    .await?
            }
            false => String::new(),
        })
    }

    /// A property as a text, empty when the model has no such property or no value for it.
    pub fn text(&self, name: &str) -> String {
        self.text_or(name, "")
    }

    /// A property as a text, the fallback when the model has no such property or no value for it.
    pub fn text_or(&self, name: &str, fallback: &str) -> String {
        self.elastic.text(name).unwrap_or_else(|| fallback.to_owned())
    }
}

fn prefixed(prefix: &str, name: &str) -> String {
    let mut characters = name.chars();

    match (prefix.is_empty(), characters.next()) {
        (false, Some(first)) => format!("{prefix}{}{}", first.to_uppercase(), characters.as_str()),
        _ => name.to_owned(),
    }
}
