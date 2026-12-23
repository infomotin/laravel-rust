use laravel::model::{create, factory, model, Faker, IntoCreate, BelongsTo};
use laravel::time::Timestamp;

use crate::models::{Organization, Category, Supplier};

#[model]
pub struct Product {
    pub id: u64,
    pub organization_id: u64,
    pub category_id: Option<u64>,
    pub supplier_id: Option<u64>,
    pub name: String,
    pub sku: String,
    pub barcode: Option<String>,
    pub description: Option<String>,
    pub unit: String,
    pub cost_price: String,
    pub sale_price: String,
    pub wholesale_price: Option<String>,
    pub min_stock_level: i32,
    pub max_stock_level: Option<i32>,
    pub track_stock: bool,
    pub is_active: bool,
    pub image: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to]
    pub supplier: BelongsTo<Option<Supplier>>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            organization_id: 1,
            category_id: None::<u64>,
            supplier_id: None::<u64>,
            name: "Test Product".to_string(),
            sku: "TEST-0001".to_string(),
            barcode: None,
            description: Some("Test product description".to_string()),
            unit: "pcs".to_string(),
            cost_price: "10000".to_string(),
            sale_price: "15000".to_string(),
            wholesale_price: Some("12000".to_string()),
            min_stock_level: 5,
            max_stock_level: Some(100),
            track_stock: true,
            is_active: true,
            image: None,
        })
    }
}
