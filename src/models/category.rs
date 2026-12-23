use laravel::model::{create, factory, model, Faker, IntoCreate, HasMany, BelongsTo, BelongsTo, HasMany};
use laravel::time::Timestamp;

use crate::models::{Organization, Category, Product};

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
    #[belongs_to(Category)]
    pub parent: BelongsTo<Category>,
    #[has_many]
    pub children: HasMany<Category>,
    #[has_many]
    pub products: HasMany<Product>,
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let name = fake.word();
        let slug = name.to_lowercase();
        create!(Category {
            organization_id: 1,
            parent_id: None::<u64>,
            name,
            slug: fake.unique().slug(&slug),
            description: Some(fake.sentence(5..10)),
            image: None,
            sort_order: fake.number(0..100),
            is_active: true,
        })
    }
}