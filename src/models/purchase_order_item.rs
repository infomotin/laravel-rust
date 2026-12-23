use laravel::model::{create, factory, model, Faker, IntoCreate, BelongsTo};
use laravel::time::Timestamp;

use crate::models::{PurchaseOrder, Product};

#[model]
pub struct PurchaseOrderItem {
    pub id: u64,
    pub purchase_order_id: u64,
    pub product_id: u64,
    pub quantity_ordered: i32,
    pub quantity_received: i32,
    pub unit_cost: rust_decimal::Decimal,
    pub total_cost: rust_decimal::Decimal,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub purchase_order: BelongsTo<PurchaseOrder>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(PurchaseOrderItem)]
pub struct PurchaseOrderItemFactory;

impl PurchaseOrderItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PurchaseOrderItem> {
        let qty = fake.number(1..100);
        let unit_cost = rust_decimal::Decimal::new(fake.number(100..50000), 4);
        create!(PurchaseOrderItem {
            purchase_order_id: 1,
            product_id: 1,
            quantity_ordered: qty,
            quantity_received: fake.number(0..qty),
            unit_cost,
            total_cost: unit_cost * rust_decimal::Decimal::from(qty),
            notes: Some(fake.sentence(3..10)),
        })
    }
}