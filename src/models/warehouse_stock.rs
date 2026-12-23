use laravel::model::{create, factory, model, Faker, IntoCreate, BelongsTo};
use laravel::time::Timestamp;

use crate::models::{Organization, Product, Warehouse};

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
    fn definition(_fake: &mut Faker) -> impl IntoCreate<WarehouseStock> {
        create!(WarehouseStock {
            organization_id: 1,
            warehouse_id: 1,
            product_id: 1,
            quantity: 100,
            reserved_quantity: 10,
            available_quantity: 90,
        })
    }
}
