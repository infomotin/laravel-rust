use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("purchase_orders", |table| {
            table.id();
            table.foreign_id("organization_id")->constrained()->cascade_on_delete();
            table.foreign_id("supplier_id")->constrained()->cascade_on_delete();
            table.foreign_id("warehouse_id")->constrained()->cascade_on_delete();
            table.string("po_number")->unique();
            table.string("status")->default("draft"); // draft, pending, approved, ordered, partial, received, cancelled
            table.date("order_date");
            table.date("expected_date")->nullable();
            table.date("received_date")->nullable();
            table.decimal("subtotal", 15, 4)->default(0);
            table.decimal("tax_amount", 15, 4)->default(0);
            table.decimal("shipping_amount", 15, 4)->default(0);
            table.decimal("discount_amount", 15, 4)->default(0);
            table.decimal("total_amount", 15, 4)->default(0);
            table.text("notes")->nullable();
            table.text("supplier_notes")->nullable();
            table.foreign_id("created_by")->constrained("users")->cascade_on_delete();
            table.foreign_id("approved_by")->nullable()->constrained("users")->null_on_delete();
            table.timestamps();

            table.unique(["organization_id", "po_number"]);
            table.index(["organization_id", "supplier_id"]);
            table.index(["organization_id", "warehouse_id"]);
            table.index(["organization_id", "status"]);
            table.index(["organization_id", "order_date"]);
        })
        .await
}