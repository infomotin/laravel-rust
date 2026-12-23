use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("purchase_order_items", |table| {
            table.id();
            table.foreign_id("purchase_order_id")->constrained()->cascade_on_delete();
            table.foreign_id("product_id")->constrained()->cascade_on_delete();
            table.integer("quantity_ordered");
            table.integer("quantity_received")->default(0);
            table.decimal("unit_cost", 15, 4)->default(0);
            table.decimal("total_cost", 15, 4)->default(0);
            table.text("notes")->nullable();
            table.timestamps();

            table.index(["purchase_order_id", "product_id"]);
        })
        .await
}