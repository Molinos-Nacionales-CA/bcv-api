use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activity_logs", |table| {
            table.id();
            table.string("event").length(20);
            table.string("subject_type").length(50);
            table.string("subject_id").length(64);
            table.string("subject_label").length(255).nullable();
            table.foreign_id("causer_id").nullable().references("users").null_on_delete();
            table.string("causer_name").length(255).nullable();
            table.jsonb("properties");
            table.timestamps();

            table.index("subject_type");
            table.index("created_at");
        })
        .await
}
