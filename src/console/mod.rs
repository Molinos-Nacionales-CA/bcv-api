pub mod commands;

use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

use crate::jobs::SyncRates;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .job(SyncRates)
        .name("bcv-fetch")
        .every_six_hours()
        .weekdays()
        .without_overlapping_for(15.minutes());
}
