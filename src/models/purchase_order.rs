use laravel::model::{create, factory, model, Faker, IntoCreate, HasMany, BelongsTo};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Organization, Supplier, Warehouse, User, PurchaseOrderItem};

#[model]
pub struct PurchaseOrder {
    pub id: u64,
    pub organization_id: u64,
    pub supplier_id: u64,
    pub warehouse_id: u64,
    pub po_number: String,
    pub status: String, // draft, pending, approved, ordered, partial, received, cancelled
    pub order_date: Date,
    pub expected_date: Option<Date>,
    pub received_date: Option<Date>,
    pub subtotal: String,
    pub tax_amount: String,
    pub shipping_amount: String,
    pub discount_amount: String,
    pub total_amount: String,
    pub notes: Option<String>,
    pub supplier_notes: Option<String>,
    pub created_by: u64,
    pub approved_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub supplier: BelongsTo<Supplier>,
    #[belongs_to]
    pub warehouse: BelongsTo<Warehouse>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
    #[belongs_to(foreign_key = "approved_by")]
    pub approver: BelongsTo<Option<User>>,
    #[has_many]
    pub items: HasMany<PurchaseOrderItem>,
}

#[factory(PurchaseOrder)]
pub struct PurchaseOrderFactory;

impl PurchaseOrderFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PurchaseOrder> {
        create!(PurchaseOrder {
            organization_id: 1,
            supplier_id: 1,
            warehouse_id: 1,
            po_number: "PO-0001".to_string(),
            status: "draft".to_string(),
            order_date: Date::new(2024, 1, 1).unwrap(),
            expected_date: None,
            received_date: None,
            subtotal: "10000.0000".to_string(),
            tax_amount: "500.0000".to_string(),
            shipping_amount: "100.0000".to_string(),
            discount_amount: "50.0000".to_string(),
            total_amount: "10550.0000".to_string(),
            notes: Some("Test purchase order".to_string()),
            supplier_notes: Some("Test supplier notes".to_string()),
            created_by: 1,
            approved_by: None::<u64>,
        })
    }
}
