use laravel::console::{Console, clap};

use crate::bcv::sync;
use crate::jobs::SyncRates;

#[derive(clap::Parser)]
#[command(name = "bcv:fetch")]
pub struct FetchRates {
    /// Encola la actualización en lugar de ejecutarla ahora.
    #[arg(long)]
    queued: bool,
}

#[laravel::console::command]
impl FetchRates {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        if self.queued {
            SyncRates.dispatch().await?;
            console.success("Actualización del BCV encolada.");

            return Ok(());
        }

        let Some(result) = sync::sync_locked().await? else {
            console.warn("Ya hay una actualización del BCV en curso.");
            return Ok(());
        };

        for rate in &result.rates {
            console.line(format!(
                "{}  {}  {}",
                rate.currency_code,
                rate.rate.as_deref().unwrap_or("—"),
                rate.status
            ));
        }

        if result.status == "failed" {
            console.error(result.summary());
            return Err(laravel::Error::msg(result.summary()));
        }

        console.success(result.summary());

        Ok(())
    }
}
