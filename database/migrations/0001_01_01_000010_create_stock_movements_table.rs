use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            table.foreign_id("organization_id")->constrained()->cascade_on_delete();
            table.foreign_id("warehouse_id")->constrained()->cascade_on_delete();
            table.foreign_id("product_id")->constrained()->cascade_on_delete();
            table.string("type"); // in, out, transfer_in, transfer_out, adjustment, return
            table.string("reference_type")->nullable(); // purchase_order, sale_order, transfer, adjustment
            table.foreign_id("reference_id")->nullable();
            table.integer("quantity");
            table.integer("balance_after");
            table.decimal("unit_cost", 15, 4)->nullable();
            table.decimal("total_cost", 15, 4)->nullable();
            table.text("notes")->nullable();
            table.foreign_id("user_id")->constrained()->cascade_on_delete();
            table.timestamps();

            table.index(["organization_id", "warehouse_id", "product_id"]);
            table.index(["organization_id", "type"]);
            table.index(["organization_id", "reference_type", "reference_id"]);
            table.index(["organization_id", "created_at"]);
        })
        .await
}