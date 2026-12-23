use laravel::model::{create, factory, model, Faker, IntoCreate, BelongsTo, BelongsTo, HasMany};
use laravel::time::Timestamp;

use crate::models::{Organization, Warehouse, Product, User};

#[model]
pub struct StockMovement {
    pub id: u64,
    pub organization_id: u64,
    pub warehouse_id: u64,
    pub product_id: u64,
    pub type: String, // in, out, transfer_in, transfer_out, adjustment, return
    pub reference_type: Option<String>,
    pub reference_id: Option<u64>,
    pub quantity: i32,
    pub balance_after: i32,
    pub unit_cost: Option<rust_decimal::Decimal>,
    pub total_cost: Option<rust_decimal::Decimal>,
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
    fn definition(fake: &mut Faker) -> impl IntoCreate<StockMovement> {
        let types = ["in", "out", "transfer_in", "transfer_out", "adjustment", "return"];
        let movement_type = fake.pick(&types);
        create!(StockMovement {
            organization_id: 1,
            warehouse_id: 1,
            product_id: 1,
            type: movement_type.to_string(),
            reference_type: None::<String>,
            reference_id: None::<u64>,
            quantity: fake.number(-100..100),
            balance_after: fake.number(0..1000),
            unit_cost: Some(rust_decimal::Decimal::new(fake.number(100..50000), 4)),
            total_cost: Some(rust_decimal::Decimal::new(fake.number(1000..500000), 4)),
            notes: Some(fake.sentence(5..15)),
            user_id: 1,
        })
    }
}