use laravel::model::{create, factory, model, Faker, IntoCreate, BelongsTo};
use laravel::time::Timestamp;

use crate::models::PurchaseOrder;

#[model]
pub struct PurchaseOrderItem {
    pub id: u64,
    pub purchase_order_id: u64,
    pub product_id: u64,
    pub quantity_ordered: i32,
    pub quantity_received: i32,
    pub unit_cost: String,
    pub total_cost: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub purchase_order: BelongsTo<PurchaseOrder>,
}

#[factory(PurchaseOrderItem)]
pub struct PurchaseOrderItemFactory;

impl PurchaseOrderItemFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PurchaseOrderItem> {
        create!(PurchaseOrderItem {
            purchase_order_id: 1,
            product_id: 1,
            quantity_ordered: 10,
            quantity_received: 5,
            unit_cost: "10.0000".to_string(),
            total_cost: "100.0000".to_string(),
            notes: Some("Test purchase order item".to_string()),
        })
    }
}
