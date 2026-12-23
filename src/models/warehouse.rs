use laravel::model::{create, factory, model, Faker, IntoCreate, HasMany, BelongsTo};
use laravel::time::Timestamp;

use crate::models::{Organization, WarehouseStock, PurchaseOrder};

#[model]
pub struct Warehouse {
    pub id: u64,
    pub organization_id: u64,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub contact_name: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub is_default: bool,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[has_many]
    pub stock: HasMany<WarehouseStock>,
    #[has_many]
    pub purchase_orders: HasMany<PurchaseOrder>,
}

#[factory(Warehouse)]
pub struct WarehouseFactory;

impl WarehouseFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Warehouse> {
        create!(Warehouse {
            organization_id: 1,
            name: "Warehouse".to_string(),
            code: "WH001".to_string(),
            description: None,
            address: None,
            city: None,
            state: None,
            postal_code: None,
            country: "US".to_string(),
            contact_name: None,
            contact_email: None,
            contact_phone: None,
            is_default: false,
            is_active: true,
        })
    }
}
