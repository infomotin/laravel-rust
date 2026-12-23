use laravel::model::{create, factory, model, Faker, IntoCreate, HasMany, BelongsTo};
use laravel::time::Timestamp;

use crate::models::{Organization, Product};

#[model]
pub struct Category {
    pub id: u64,
    pub organization_id: u64,
    pub parent_id: Option<u64>,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub image: Option<String>,
    pub sort_order: i32,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub parent: BelongsTo<Option<Category>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Category>,
    #[has_many]
    pub products: HasMany<Product>,
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            organization_id: 1,
            parent_id: None::<u64>,
            name: "Test Category".to_string(),
            slug: "test-category".to_string(),
            description: Some("Test category description".to_string()),
            image: None,
            sort_order: 0,
            is_active: true,
        })
    }
}
