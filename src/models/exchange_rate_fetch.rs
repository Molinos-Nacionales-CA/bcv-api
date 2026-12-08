use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[model]
pub struct ExchangeRateFetch {
    pub id: i64,
    pub status: String,
    pub source_date: Option<Date>,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub duration_ms: Option<i32>,
    pub error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
