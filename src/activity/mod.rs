use laravel::db::Value;
use laravel::model::{Changes, Model, create};
use serde_json::{Map, Value as Json};

use crate::models::{ActivityLog, ApiKey, ExchangeRate, ExchangeRateFetch, User};

/// Columnas que nunca se guardan en el log: el framework las mueve en cada escritura.
const SKIPPED_COLUMNS: [&str; 2] = ["created_at", "updated_at"];

/// Columnas cuyo valor es sensible: se registra que cambiaron, pero no sus valores.
const REDACTED_COLUMNS: [&str; 3] = ["password", "remember_token", "key_hash"];

/// Columnas que la API actualiza en cada petición y que no merecen una entrada de actividad.
const USAGE_COLUMNS: [&str; 2] = ["last_used_at", "last_used_ip"];

const CAUSER_ID: &str = "activity.causer_id";
const CAUSER_NAME: &str = "activity.causer_name";

/// Etiqueta legible de un modelo dentro del log.
pub trait ActivitySubject: Model {
    fn activity_label(&self) -> String;
}

impl ActivitySubject for ApiKey {
    fn activity_label(&self) -> String {
        self.name.clone()
    }
}

impl ActivitySubject for User {
    fn activity_label(&self) -> String {
        self.email.clone()
    }
}

impl ActivitySubject for ExchangeRate {
    fn activity_label(&self) -> String {
        self.currency_code.clone()
    }
}

impl ActivitySubject for ExchangeRateFetch {
    fn activity_label(&self) -> String {
        format!("{} · {}", self.status, self.started_at)
    }
}

/// Guarda en el contexto de la petición quién provoca las escrituras siguientes.
pub fn set_causer(id: i64, name: &str) {
    laravel::context::add_hidden(CAUSER_ID, id);
    laravel::context::add_hidden(CAUSER_NAME, name);
}

pub async fn record_created<M: ActivitySubject>(model: &M) -> laravel::Result<()> {
    record("created", model, None).await
}

pub async fn record_updated<M: ActivitySubject>(
    model: &M,
    changes: &Changes<M>,
) -> laravel::Result<()> {
    record("updated", model, Some(changes)).await
}

pub async fn record_deleted<M: ActivitySubject>(model: &M) -> laravel::Result<()> {
    record("deleted", model, None).await
}

async fn record<M: ActivitySubject>(
    event: &str,
    model: &M,
    changes: Option<&Changes<M>>,
) -> laravel::Result<()> {
    let entries = match changes {
        Some(changes) => {
            if changes.is_empty() || is_usage_touch(changes) {
                return Ok(());
            }

            update_entries(changes)
        }
        None if event == "deleted" => column_entries(model, false),
        None => column_entries(model, true),
    };

    let properties = Json::Object(Map::from_iter([(
        "changes".to_owned(),
        Json::Object(entries),
    )]));

    let causer_id: Option<i64> = laravel::context::get_hidden(CAUSER_ID);
    let causer_name: Option<String> = laravel::context::get_hidden(CAUSER_NAME);

    create!(ActivityLog {
        event: event.to_owned(),
        subject_type: M::META.morph.to_owned(),
        subject_id: M::META.key.get(model).to_string(),
        subject_label: Some(model.activity_label()),
        causer_id: causer_id,
        causer_name: causer_name,
        properties: properties,
    })
    .await?;

    Ok(())
}

fn is_usage_touch<M>(changes: &Changes<M>) -> bool {
    changes
        .columns()
        .filter(|column| !SKIPPED_COLUMNS.contains(column))
        .all(|column| USAGE_COLUMNS.contains(&column))
}

fn update_entries<M: Model>(changes: &Changes<M>) -> Map<String, Json> {
    let mut entries = Map::new();

    for change in changes.iter() {
        if SKIPPED_COLUMNS.contains(&change.column) {
            continue;
        }

        entries.insert(
            change.column.to_owned(),
            change_entry(change.column, Some(&change.old), Some(&change.new)),
        );
    }

    entries
}

fn column_entries<M: Model>(model: &M, created: bool) -> Map<String, Json> {
    let mut entries = Map::new();

    for field in M::META.columns {
        if SKIPPED_COLUMNS.contains(&field.name) {
            continue;
        }

        let value = (field.value)(model);
        let (old, new) = if created {
            (None, Some(&value))
        } else {
            (Some(&value), None)
        };

        entries.insert(field.name.to_owned(), change_entry(field.name, old, new));
    }

    entries
}

fn change_entry(column: &str, old: Option<&Value<'_>>, new: Option<&Value<'_>>) -> Json {
    if REDACTED_COLUMNS.contains(&column) {
        return Json::Object(Map::from_iter([("redacted".to_owned(), Json::Bool(true))]));
    }

    let mut entry = Map::new();

    if let Some(old) = old {
        entry.insert("old".to_owned(), value_json(old));
    }

    if let Some(new) = new {
        entry.insert("new".to_owned(), value_json(new));
    }

    Json::Object(entry)
}

fn value_json(value: &Value<'_>) -> Json {
    match value {
        Value::Boolean(value) => value.map_or(Json::Null, Json::Bool),
        Value::SmallInteger(value) => value.map_or(Json::Null, Json::from),
        Value::Integer(value) => value.map_or(Json::Null, Json::from),
        Value::BigInteger(value) => value.map_or(Json::Null, Json::from),
        Value::UnsignedInteger(value) => value.map_or(Json::Null, Json::from),
        Value::Real(value) => value.map_or(Json::Null, |value| Json::from(f64::from(value))),
        Value::Double(value) => value.map_or(Json::Null, Json::from),
        Value::Text(value) => value
            .as_ref()
            .map_or(Json::Null, |value| Json::from(value.to_string())),
        Value::Binary(value) => value.as_ref().map_or(Json::Null, |value| {
            Json::from(format!("{} bytes", value.len()))
        }),
        Value::Date(value) => display(value),
        Value::Time(value) => display(value),
        Value::DateTime(value) => display(value),
        Value::Timestamp(value) => display(value),
        Value::Decimal(value) => display(value),
        Value::Json(value) => value.as_ref().map_or(Json::Null, |value| {
            serde_json::to_value(value).unwrap_or(Json::Null)
        }),
        Value::Uuid(value) => display(value),
        Value::Ulid(value) => display(value),
        Value::Vector(value) => value.as_ref().map_or(Json::Null, |value| {
            Json::from(format!("[{} valores]", value.len()))
        }),
        _ => Json::Null,
    }
}

fn display<T: std::fmt::Display>(value: &Option<T>) -> Json {
    value
        .as_ref()
        .map_or(Json::Null, |value| Json::from(value.to_string()))
}
