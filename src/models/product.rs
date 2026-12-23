use laravel::model::{create, factory, model, Faker, IntoCreate, HasMany, BelongsTo, HasMany, HasOne};
use laravel::time::Timestamp;

use crate::models::{Organization, Category, Supplier, WarehouseStock, StockMovement, PurchaseOrderItem};

#[model]
pub struct Product {
    pub id: u64,
    pub organization_id: u64,
    pub category_id: Option<u64>,
    pub supplier_id: Option<u64>,
    pub name: String,
    pub sku: String,
    pub barcode: Option<String>,
    pub description: Option<String>,
    pub unit: String,
    pub cost_price: rust_decimal::Decimal,
    pub sale_price: rust_decimal::Decimal,
    pub wholesale_price: Option<rust_decimal::Decimal>,
    pub min_stock_level: i32,
    pub max_stock_level: Option<i32>,
    pub track_stock: bool,
    pub is_active: bool,
    pub image: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to]
    pub supplier: BelongsTo<Supplier>,
    #[has_many]
    pub warehouse_stock: HasMany<WarehouseStock>,
    #[has_many]
    pub stock_movements: HasMany<StockMovement>,
    #[has_many]
    pub purchase_order_items: HasMany<PurchaseOrderItem>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        let name = fake.word() + " " + &fake.word();
        let sku = fake.unique().bothify("SKU-####-??");
        create!(Product {
            organization_id: 1,
            category_id: None::<u64>,
            supplier_id: None::<u64>,
            name,
            sku,
            barcode: Some(fake.ean13()),
            description: Some(fake.paragraph(2..4)),
            unit: "pcs".to_string(),
            cost_price: rust_decimal::Decimal::new(fake.number(100..50000), 4),
            sale_price: rust_decimal::Decimal::new(fake.number(1500..80000), 4),
            wholesale_price: Some(rust_decimal::Decimal::new(fake.number(1200..60000), 4)),
            min_stock_level: fake.number(0..20),
            max_stock_level: Some(fake.number(100..1000)),
            track_stock: true,
            is_active: true,
            image: None,
        })
    }
}