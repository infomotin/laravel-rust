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
    #[belongs_to_many(User)]
    pub users: BelongsToMany<User>,
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Organization> {
        let name = fake.company();
        let slug = name.to_lowercase().replace(" ", "-");
        create!(Organization {
            name,
            slug: fake.unique().slug(&slug),
            description: Some(fake.paragraph(1..3)),
            email: Some(fake.company_email()),
            phone: Some(fake.phone_number()),
            address: Some(fake.street_address()),
            city: Some(fake.city()),
            state: Some(fake.state_abbr()),
            postal_code: Some(fake.postcode()),
            country: "US".to_string(),
            is_active: true,
        })
    }
}