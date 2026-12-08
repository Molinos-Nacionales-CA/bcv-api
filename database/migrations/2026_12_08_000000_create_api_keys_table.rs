use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("api_keys", |table| {
            table.id();
            table.string("name").length(100);
            table.string("key_prefix").length(16);
            table.string("last_four").length(4);
            table.string("key_hash").length(64);
            table.string("scopes").length(255);
            table.timestamp("last_used_at").nullable();
            table.string("last_used_ip").length(45).nullable();
            table.timestamp("expires_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.foreign_id("revoked_by").nullable().references("users").null_on_delete();
            table.timestamps();

            table.unique("key_hash");
            table.index("revoked_at");
            table.index("expires_at");
        })
        .await
}
