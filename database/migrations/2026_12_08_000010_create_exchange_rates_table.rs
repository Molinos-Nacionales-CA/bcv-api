use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exchange_rates", |table| {
            table.id();
            table.string("currency_code").length(3);
            table.decimal("rate", 20, 8);
            table.date("rate_date");
            table.string("source").length(16).default("bcv");
            table.timestamp("fetched_at");
            table.timestamps();

            table.unique(["currency_code", "rate_date"]);
            table.index("rate_date");
        })
        .await
}
