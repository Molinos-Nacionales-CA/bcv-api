use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exchange_rate_fetches", |table| {
            table.id();
            table.string("status").length(16);
            table.date("source_date").nullable();
            table.timestamp("started_at");
            table.timestamp("finished_at").nullable();
            table.integer("duration_ms").nullable();
            table.text("error").nullable();
            table.timestamps();

            table.index("started_at");
        })
        .await
}
