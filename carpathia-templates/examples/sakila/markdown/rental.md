# sakila::def::rental

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| customer_id | int(10) unsigned | NOT NULL |  | fk_rental_customer, rental_date, rental_date |
| inventory_id | int(10) unsigned | NOT NULL |  | rental_date, fk_rental_inventory, rental_date |
| last_update | timestamp | NOT NULL | current_timestamp() |  |
| rental_date | datetime | NOT NULL |  | rental_date, rental_date |
| rental_id | int(11) | NOT NULL |  | PRIMARY, PRIMARY |
| return_date | datetime | — | NULL |  |
| staff_id | int(10) unsigned | NOT NULL |  | fk_rental_staff, fk_rental_staff |


## Referenced tables


- `customer_id` → [customer](customer.md).customer_id (`fk_rental_customer`)
- `inventory_id` → [inventory](inventory.md).inventory_id (`fk_rental_inventory`)
- `staff_id` → [staff](staff.md).staff_id (`fk_rental_staff`)