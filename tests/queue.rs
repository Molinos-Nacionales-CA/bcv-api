use app::jobs::SyncRates;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_scheduler_lists_the_rates_sync_job(app: Application) {
    app.command("schedule:list")
        .await
        .assert_successful()
        .assert_output_contains("bcv-fetch");
}

#[laravel::test]
async fn the_rates_sync_job_can_be_queued(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    SyncRates.dispatch().await?;

    queue.assert_pushed::<SyncRates>();

    Ok(())
}
