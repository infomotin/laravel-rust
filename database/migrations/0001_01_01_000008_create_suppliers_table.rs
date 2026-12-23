use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("suppliers", |table| {
            table.id();
            table.foreign_id("organization_id")->constrained()->cascade_on_delete();
            table.string("name");
            table.string("code")->unique();
            table.string("contact_name")->nullable();
            table.string("email")->nullable();
            table.string("phone")->nullable();
            table.string("address")->nullable();
            table.string("city")->nullable();
            table.string("state")->nullable();
            table.string("postal_code")->nullable();
            table.string("country")->default("US");
            table.text("notes")->nullable();
            table.boolean("is_active")->default(true);
            table.timestamps();

            table.unique(["organization_id", "code"]);
            table.index(["organization_id", "is_active"]);
        })
        .await
}