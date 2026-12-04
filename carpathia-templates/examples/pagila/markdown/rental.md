# public::pagila;;rental

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| customer_id | integer | NOT NULL |  | rental_customer_id_fkey, customer_id_not_null |
| inventory_id | integer | NOT NULL |  | rental_inventory_id_fkey, inventory_id_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |
| rental_date | timestamp with time zone | NOT NULL |  | rental_date_not_null |
| rental_id | integer | NOT NULL | nextval('rental_rental_id_seq'::regclass) | rental_id_not_null, rental_pkey |
| return_date | timestamp with time zone | — |  |  |
| staff_id | integer | NOT NULL |  | staff_id_not_null, rental_staff_id_fkey |


## Referenced tables


- `customer_id` → [customer](customer.md).customer_id (`rental_customer_id_fkey`)
- `inventory_id` → [inventory](inventory.md).inventory_id (`rental_inventory_id_fkey`)
- `staff_id` → [staff](staff.md).staff_id (`rental_staff_id_fkey`)