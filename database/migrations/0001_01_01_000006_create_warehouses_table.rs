use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("warehouses", |table| {
            table.id();
            table.foreign_id("organization_id")->constrained()->cascade_on_delete();
            table.string("name");
            table.string("code")->unique();
            table.text("description")->nullable();
            table.string("address")->nullable();
            table.string("city")->nullable();
            table.string("state")->nullable();
            table.string("postal_code")->nullable();
            table.string("country")->default("US");
            table.string("contact_name")->nullable();
            table.string("contact_email")->nullable();
            table.string("contact_phone")->nullable();
            table.boolean("is_default")->default(false);
            table.boolean("is_active")->default(true);
            table.timestamps();

            table.index(["organization_id", "is_active"]);
        })
        .await
}