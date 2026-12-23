use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organization_users", |table| {
            table.id();
            table.foreign_id("organization_id")->constrained()->cascade_on_delete();
            table.foreign_id("user_id")->constrained()->cascade_on_delete();
            table.string("role")->default("member"); // admin, manager, member, viewer
            table.boolean("is_active")->default(true);
            table.timestamps();

            table.unique(["organization_id", "user_id"]);
            table.index(["organization_id", "role"]);
        })
        .await
}