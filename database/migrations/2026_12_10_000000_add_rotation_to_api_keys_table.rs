use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("api_keys", |table| {
            table.timestamp("rotated_at").nullable();
            table.foreign_id("rotated_by").nullable().references("users").null_on_delete();
        })
        .await
}
