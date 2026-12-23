use laravel::model::{create, factory, model, Faker, IntoCreate, HasMany, BelongsTo};
use laravel::time::Timestamp;

use crate::models::Organization;

#[model]
pub struct Product {
    pub id: u64,
    pub organization_id: u64,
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
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        let name = fake.word() + " " + &fake.word();
        let sku = format!("SKU-{:04}", fake.number(0..9999));
        create!(Product {
            organization_id: 1,
            name,
            sku,
            barcode: None,
            description: Some(fake.sentence()),
            unit: "pcs".to_string(),
            cost_price: format!("{}", fake.number(100..50000)),
            sale_price: format!("{}", fake.number(1500..80000)),
            wholesale_price: Some(format!("{}", fake.number(1200..60000))),
            min_stock_level: fake.number(0..20),
            max_stock_level: Some(fake.number(100..1000)),
            track_stock: true,
            is_active: true,
            image: None,
        })
    }
}