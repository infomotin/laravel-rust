use laravel::model::{create, factory, model, Faker, IntoCreate, BelongsTo, HasMany};
use laravel::time::Timestamp;

use crate::models::{Organization, Supplier, Warehouse, User, PurchaseOrderItem};

#[model]
pub struct PurchaseOrder {
    pub id: u64,
    pub organization_id: u64,
    pub supplier_id: u64,
    pub warehouse_id: u64,
    pub po_number: String,
    pub status: String, // draft, pending, approved, ordered, partial, received, cancelled
    pub order_date: chrono::NaiveDate,
    pub expected_date: Option<chrono::NaiveDate>,
    pub received_date: Option<chrono::NaiveDate>,
    pub subtotal: rust_decimal::Decimal,
    pub tax_amount: rust_decimal::Decimal,
    pub shipping_amount: rust_decimal::Decimal,
    pub discount_amount: rust_decimal::Decimal,
    pub total_amount: rust_decimal::Decimal,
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
    #[belongs_to]
    pub creator: BelongsTo<User>,
    #[belongs_to(User, "approved_by")]
    pub approver: BelongsTo<User>,
    #[has_many]
    pub items: HasMany<PurchaseOrderItem>,
}

#[factory(PurchaseOrder)]
pub struct PurchaseOrderFactory;

impl PurchaseOrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PurchaseOrder> {
        let statuses = ["draft", "pending", "approved", "ordered", "partial", "received", "cancelled"];
        let status = fake.pick(&statuses);
        create!(PurchaseOrder {
            organization_id: 1,
            supplier_id: 1,
            warehouse_id: 1,
            po_number: fake.unique().bothify("PO-####-???"),
            status: status.to_string(),
            order_date: chrono::Local::now().naive_local().date(),
            expected_date: Some(chrono::Local::now().naive_local().date() + chrono::Duration::days(fake.number(1..30))),
            received_date: None,
            subtotal: rust_decimal::Decimal::new(fake.number(10000..500000), 4),
            tax_amount: rust_decimal::Decimal::new(fake.number(0..50000), 4),
            shipping_amount: rust_decimal::Decimal::new(fake.number(0..20000), 4),
            discount_amount: rust_decimal::Decimal::new(fake.number(0..10000), 4),
            total_amount: rust_decimal::Decimal::new(fake.number(10000..600000), 4),
            notes: Some(fake.paragraph(1..3)),
            supplier_notes: Some(fake.paragraph(1..2)),
            created_by: 1,
            approved_by: None::<u64>,
        })
    }
}