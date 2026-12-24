use std::collections::HashMap;
use std::sync::Arc;

use sea_orm::sea_query::{Alias, Expr, ExprTrait, JoinType, Query};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr};
use tokio::sync::Mutex;

/// The texts of the interface in the language of a request, read in the tables the Yii starter translates from
/// (`yii_source_message` and `yii_message`): the messages of a category are read once for a request.
pub struct Translator {
    database: DatabaseConnection,
    table_prefix: String,
    locale: String,
    messages: Mutex<HashMap<String, Arc<HashMap<String, String>>>>,
}

impl Translator {
    pub fn new(database: DatabaseConnection, table_prefix: impl Into<String>, locale: impl Into<String>) -> Translator {
        Translator {
            database,
            table_prefix: table_prefix.into(),
            locale: locale.into(),
            messages: Mutex::new(HashMap::new()),
        }
    }

    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// The translation of a message, the message itself when the category has none in this language.
    pub async fn translate(&self, id: &str, category: &str) -> Result<String, DbErr> {
        let messages = self.read_messages(category).await?;

        Ok(messages.get(id).cloned().unwrap_or_else(|| id.to_owned()))
    }

    async fn read_messages(&self, category: &str) -> Result<Arc<HashMap<String, String>>, DbErr> {
        let mut known = self.messages.lock().await;
        let messages = match known.get(category) {
            Some(messages) => Arc::clone(messages),
            None => {
                let messages = Arc::new(self.query_messages(category).await?);

                known.insert(category.to_owned(), Arc::clone(&messages));
                messages
            }
        };

        Ok(messages)
    }

    async fn query_messages(&self, category: &str) -> Result<HashMap<String, String>, DbErr> {
        let source = Alias::new("ts");
        let translated = Alias::new("td");
        let id = Alias::new("id");
        let statement = Query::select()
            .column((source.clone(), Alias::new("message_id")))
            .column((translated.clone(), Alias::new("translation")))
            .from_as(
                Alias::new(format!("{}yii_source_message", self.table_prefix)),
                source.clone(),
            )
            .join_as(
                JoinType::InnerJoin,
                Alias::new(format!("{}yii_message", self.table_prefix)),
                translated.clone(),
                Expr::col((translated.clone(), id.clone())).equals((source.clone(), id)),
            )
            .and_where(Expr::col((translated, Alias::new("locale"))).eq(self.locale.as_str()))
            .and_where(Expr::col((source, Alias::new("category"))).eq(category))
            .to_owned();
        let mut messages = HashMap::new();

        for row in self.database.query_all(&statement).await? {
            let message_id: String = row.try_get("", "message_id")?;
            let translation: Option<String> = row.try_get("", "translation")?;

            if let Some(translation) = translation {
                messages.insert(message_id, translation);
            }
        }

        Ok(messages)
    }
}
