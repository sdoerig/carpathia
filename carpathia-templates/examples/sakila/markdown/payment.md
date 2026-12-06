# sakila::def::payment

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| amount | decimal(5,2) | NOT NULL |  | NotNull  |
| customer_id | int(10) unsigned | NOT NULL |  | NotNull fk_payment_customer, ForeignKey fk_payment_customer |
| last_update | timestamp | — | current_timestamp() |  |
| payment_date | datetime | NOT NULL |  | NotNull  |
| payment_id | int(10) unsigned | NOT NULL |  | PrimaryKey PRIMARY, NotNull PRIMARY |
| rental_id | int(11) | — | NULL | ForeignKey fk_payment_rental |
| staff_id | int(10) unsigned | NOT NULL |  | NotNull fk_payment_staff, ForeignKey fk_payment_staff |


## Referenced tables


- `customer_id` → [customer](customer.md).customer_id (`fk_payment_customer`)
- `rental_id` → [rental](rental.md).rental_id (`fk_payment_rental`)
- `staff_id` → [staff](staff.md).staff_id (`fk_payment_staff`)