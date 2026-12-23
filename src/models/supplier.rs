use laravel::model::{create, factory, model, Faker, IntoCreate, HasMany, BelongsTo};
use laravel::time::Timestamp;

use crate::models::{Organization, Product, PurchaseOrder};

#[model]
pub struct Supplier {
    pub id: u64,
    pub organization_id: u64,
    pub name: String,
    pub code: String,
    pub contact_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub notes: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[has_many]
    pub products: HasMany<Product>,
    #[has_many]
    pub purchase_orders: HasMany<PurchaseOrder>,
}

#[factory(Supplier)]
pub struct SupplierFactory;

impl SupplierFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Supplier> {
        create!(Supplier {
            organization_id: 1,
            name: "Test Supplier".to_string(),
            code: "TEST".to_string(),
            contact_name: Some("John Doe".to_string()),
            email: Some("contact@example.com".to_string()),
            phone: Some("+1-555-0123".to_string()),
            address: Some("123 Test Street".to_string()),
            city: Some("Test City".to_string()),
            state: Some("TS".to_string()),
            postal_code: Some("12345".to_string()),
            country: "US".to_string(),
            notes: Some("Test supplier for development".to_string()),
            is_active: true,
        })
    }
}
