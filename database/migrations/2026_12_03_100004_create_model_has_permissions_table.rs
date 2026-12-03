use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("model_has_permissions", |table| {
            table.foreign_id("permission_id").constrained().cascade_on_delete();
            table.morphs("model");

            table.primary(["permission_id", "model_id", "model_type"]);
        })
        .await
}
