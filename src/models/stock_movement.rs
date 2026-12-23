use laravel::model::{create, factory, model, Faker, IntoCreate, BelongsTo};
use laravel::time::Timestamp;

use crate::models::{Organization, Warehouse, Product, User};

#[model]
pub struct StockMovement {
    pub id: u64,
    pub organization_id: u64,
    pub warehouse_id: u64,
    pub product_id: u64,
    pub r#type: String, // in, out, transfer_in, transfer_out, adjustment, return
    pub reference_type: Option<String>,
    pub reference_id: Option<u64>,
    pub quantity: i32,
    pub balance_after: i32,
    pub unit_cost: Option<String>,
    pub total_cost: Option<String>,
    pub notes: Option<String>,
    pub user_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub warehouse: BelongsTo<Warehouse>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(StockMovement)]
pub struct StockMovementFactory;

impl StockMovementFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<StockMovement> {
        create!(StockMovement {
            organization_id: 1,
            warehouse_id: 1,
            product_id: 1,
            r#type: "in".to_string(),
            reference_type: None::<String>,
            reference_id: None::<u64>,
            quantity: 10,
            balance_after: 100,
            unit_cost: Some("10.0000".to_string()),
            total_cost: Some("100.0000".to_string()),
            notes: Some("Test stock movement".to_string()),
            user_id: 1,
        })
    }
}
