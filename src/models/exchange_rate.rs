use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};

#[model]
pub struct ExchangeRate {
    pub id: i64,
    pub currency_code: String,
    pub rate: Decimal,
    pub rate_date: Date,
    pub source: String,
    pub fetched_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ExchangeRate {
    pub fn rate_string(&self) -> String {
        self.rate.with_scale(8).to_string()
    }

    pub fn is_stale(&self, stale_after_hours: i64) -> bool {
        self.fetched_at < (laravel::now() - stale_after_hours.hours()).into()
    }
}
