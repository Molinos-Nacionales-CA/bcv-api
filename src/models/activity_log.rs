use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ActivityLog {
    pub id: i64,
    pub event: String,
    pub subject_type: String,
    pub subject_id: String,
    pub subject_label: Option<String>,
    pub causer_id: Option<i64>,
    pub causer_name: Option<String>,
    pub properties: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
