use laravel::queue::{Queueable, job};

use crate::bcv::sync;

/// Actualiza las tasas del BCV en segundo plano.
///
/// El scheduler encola este job; un worker de la cola lo ejecuta.
#[derive(Queueable)]
pub struct SyncRates;

#[job(name = "bcv.fetch", tries = 3, backoff = [30.seconds(), 2.minutes()], timeout = 2.minutes())]
impl SyncRates {
    async fn handle(self) -> laravel::Result<()> {
        let Some(result) = sync::sync_locked().await? else {
            tracing::info!("ya hay una actualización del BCV en curso");

            return Ok(());
        };

        if result.status == "failed" {
            return Err(laravel::Error::msg(result.summary()));
        }

        tracing::info!(status = %result.status, "{}", result.summary());

        Ok(())
    }
}
