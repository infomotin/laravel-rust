use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.foreign_id("organization_id")->constrained()->cascade_on_delete();
            table.foreign_id("parent_id")->nullable()->constrained("categories")->null_on_delete();
            table.string("name");
            table.string("slug");
            table.text("description")->nullable();
            table.string("image")->nullable();
            table.integer("sort_order")->default(0);
            table.boolean("is_active")->default(true);
            table.timestamps();

            table.unique(["organization_id", "slug"]);
            table.index(["organization_id", "parent_id"]);
            table.index(["organization_id", "is_active"]);
        })
        .await
}