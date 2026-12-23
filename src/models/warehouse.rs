use laravel::model::{create, factory, model, Faker, IntoCreate, HasMany, BelongsTo, HasMany};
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
    fn definition(fake: &mut Faker) -> impl IntoCreate<Warehouse> {
        let name = fake.company();
        let code = name.to_uppercase().chars().filter(|c| c.is_alphanumeric()).take(4).collect::<String>();
        create!(Warehouse {
            organization_id: 1, // Will be overridden in tests
            name,
            code: fake.unique().bothify(&format!("{}??", code)),
            description: Some(fake.paragraph(1..2)),
            address: Some(fake.street_address()),
            city: Some(fake.city()),
            state: Some(fake.state_abbr()),
            postal_code: Some(fake.postcode()),
            country: "US".to_string(),
            contact_name: Some(fake.name()),
            contact_email: Some(fake.company_email()),
            contact_phone: Some(fake.phone_number()),
            is_default: false,
            is_active: true,
        })
    }
}