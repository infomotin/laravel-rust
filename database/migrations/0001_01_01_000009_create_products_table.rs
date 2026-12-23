use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("organization_id")->constrained()->cascade_on_delete();
            table.foreign_id("category_id")->nullable()->constrained("categories")->null_on_delete();
            table.foreign_id("supplier_id")->nullable()->constrained("suppliers")->null_on_delete();
            table.string("name");
            table.string("sku")->unique();
            table.string("barcode")->nullable()->unique();
            table.text("description")->nullable();
            table.string("unit")->default("pcs"); // pcs, kg, m, l, etc.
            table.decimal("cost_price", 15, 4)->default(0);
            table.decimal("sale_price", 15, 4)->default(0);
            table.decimal("wholesale_price", 15, 4)->nullable();
            table.integer("min_stock_level")->default(0);
            table.integer("max_stock_level")->nullable();
            table.boolean("track_stock")->default(true);
            table.boolean("is_active")->default(true);
            table.string("image")->nullable();
            table.timestamps();

            table.unique(["organization_id", "sku"]);
            table.index(["organization_id", "category_id"]);
            table.index(["organization_id", "supplier_id"]);
            table.index(["organization_id", "is_active"]);
            table.index(["organization_id", "track_stock"]);
        })
        .await
}