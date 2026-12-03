use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("model_has_roles", |table| {
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.morphs("model");

            table.primary(["role_id", "model_id", "model_type"]);
        })
        .await
}
