use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.string("name");
            table.string("slug")->unique();
            table.text("description")->nullable();
            table.string("email")->nullable();
            table.string("phone")->nullable();
            table.string("address")->nullable();
            table.string("city")->nullable();
            table.string("state")->nullable();
            table.string("postal_code")->nullable();
            table.string("country")->default("US");
            table.boolean("is_active")->default(true);
            table.timestamps();
        })
        .await
}