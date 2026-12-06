# public::pagila::rental

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| customer_id | integer | NOT NULL |  | NotNull customer_id_not_null, ForeignKey rental_customer_id_fkey |
| inventory_id | integer | NOT NULL |  | ForeignKey rental_inventory_id_fkey, NotNull inventory_id_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |
| rental_date | timestamp with time zone | NOT NULL |  | NotNull rental_date_not_null |
| rental_id | integer | NOT NULL | nextval('rental_rental_id_seq'::regclass) | NotNull rental_id_not_null, PrimaryKey rental_pkey |
| return_date | timestamp with time zone | — |  |  |
| staff_id | integer | NOT NULL |  | NotNull staff_id_not_null, ForeignKey rental_staff_id_fkey |


## Referenced tables


- `customer_id` → [customer](customer.md).customer_id (`rental_customer_id_fkey`)
- `inventory_id` → [inventory](inventory.md).inventory_id (`rental_inventory_id_fkey`)
- `staff_id` → [staff](staff.md).staff_id (`rental_staff_id_fkey`)