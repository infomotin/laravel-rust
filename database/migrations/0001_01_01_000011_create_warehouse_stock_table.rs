use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("warehouse_stock", |table| {
            table.id();
            table.foreign_id("organization_id")->constrained()->cascade_on_delete();
            table.foreign_id("warehouse_id")->constrained()->cascade_on_delete();
            table.foreign_id("product_id")->constrained()->cascade_on_delete();
            table.integer("quantity")->default(0);
            table.integer("reserved_quantity")->default(0);
            table.integer("available_quantity")->default(0);
            table.timestamps();

            table.unique(["warehouse_id", "product_id"]);
            table.index(["organization_id", "warehouse_id"]);
            table.index(["organization_id", "product_id"]);
        })
        .await
}