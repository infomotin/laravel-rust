use laravel::model::{create, factory, model, Faker, IntoCreate, BelongsTo, BelongsTo, HasMany};
use laravel::time::Timestamp;

use crate::models::{Organization, Warehouse, Product};

#[model]
pub struct WarehouseStock {
    pub id: u64,
    pub organization_id: u64,
    pub warehouse_id: u64,
    pub product_id: u64,
    pub quantity: i32,
    pub reserved_quantity: i32,
    pub available_quantity: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub warehouse: BelongsTo<Warehouse>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(WarehouseStock)]
pub struct WarehouseStockFactory;

impl WarehouseStockFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WarehouseStock> {
        create!(WarehouseStock {
            organization_id: 1,
            warehouse_id: 1,
            product_id: 1,
            quantity: fake.number(0..1000),
            reserved_quantity: fake.number(0..100),
            available_quantity: fake.number(0..900),
        })
    }
}