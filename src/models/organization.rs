use laravel::model::{create, factory, model, Faker, IntoCreate, HasMany, BelongsToMany};
use laravel::time::Timestamp;

use crate::models::{User, Warehouse, Category, Supplier, Product, StockMovement, PurchaseOrder};

#[model]
pub struct Organization {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub warehouses: HasMany<Warehouse>,
    #[has_many]
    pub categories: HasMany<Category>,
    #[has_many]
    pub suppliers: HasMany<Supplier>,
    #[has_many]
    pub products: HasMany<Product>,
    #[has_many]
    pub stock_movements: HasMany<StockMovement>,
    #[has_many]
    pub purchase_orders: HasMany<PurchaseOrder>,
    #[belongs_to_many(
        table = "organization_users",
        foreign_join_key = "organization_id",
        related_join_key = "user_id",
    )]
    pub users: BelongsToMany<User>,
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Organization> {
        create!(Organization {
            name: "Organization".to_string(),
            slug: "organization".to_string(),
            description: Some("Test organization".to_string()),
            email: Some("admin@test.org".to_string()),
            phone: Some("+1-555-0100".to_string()),
            address: Some("123 Test Street".to_string()),
            city: Some("Test City".to_string()),
            state: Some("TS".to_string()),
            postal_code: Some("12345".to_string()),
            country: "US".to_string(),
            is_active: true,
        })
    }
}
