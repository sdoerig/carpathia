# sakila::def::rental

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| customer_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_rental_customer, Unique rental_date, NotNull rental_date |
| inventory_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_rental_inventory, Unique rental_date, NotNull rental_date |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |
| rental_date | datetime | NOT NULL |  | NotNull rental_date, Unique rental_date |
| rental_id | int(11) | NOT NULL |  | PrimaryKey PRIMARY, NotNull PRIMARY |
| return_date | datetime | — | NULL |  |
| staff_id | int(10) unsigned | NOT NULL |  | NotNull fk_rental_staff, ForeignKey fk_rental_staff |


## Referenced tables


- `customer_id` → [customer](customer.md).customer_id (`fk_rental_customer`)
- `inventory_id` → [inventory](inventory.md).inventory_id (`fk_rental_inventory`)
- `staff_id` → [staff](staff.md).staff_id (`fk_rental_staff`)