# public::pagila;;customer

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| active | integer | — |  |  |
| activebool | boolean | NOT NULL | true | activebool_not_null |
| address_id | integer | NOT NULL |  | customer_address_id_fkey, address_id_not_null |
| create_date | date | NOT NULL | CURRENT_DATE | create_date_not_null |
| customer_id | integer | NOT NULL | nextval('customer_customer_id_seq'::regclass) | customer_pkey, customer_id_not_null |
| email | text | — |  |  |
| first_name | text | NOT NULL |  | first_name_not_null |
| last_name | text | NOT NULL |  | last_name_not_null |
| last_update | timestamp with time zone | — | now() |  |
| store_id | integer | NOT NULL |  | store_id_not_null, customer_store_id_fkey |


## Referenced tables


- `address_id` → [address](address.md).address_id (`customer_address_id_fkey`)
- `store_id` → [store](store.md).store_id (`customer_store_id_fkey`)