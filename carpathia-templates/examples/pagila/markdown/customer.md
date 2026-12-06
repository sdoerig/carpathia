# public::pagila::customer

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| active | integer | — |  |  |
| activebool | boolean | NOT NULL | true | NotNull activebool_not_null |
| address_id | integer | NOT NULL |  | ForeignKey customer_address_id_fkey, NotNull address_id_not_null |
| create_date | date | NOT NULL | CURRENT_DATE | NotNull create_date_not_null |
| customer_id | integer | NOT NULL | nextval('customer_customer_id_seq'::regclass) | NotNull customer_id_not_null, PrimaryKey customer_pkey |
| email | text | — |  |  |
| first_name | text | NOT NULL |  | NotNull first_name_not_null |
| last_name | text | NOT NULL |  | NotNull last_name_not_null |
| last_update | timestamp with time zone | — | now() |  |
| store_id | integer | NOT NULL |  | ForeignKey customer_store_id_fkey, NotNull store_id_not_null |


## Referenced tables


- `address_id` → [address](address.md).address_id (`customer_address_id_fkey`)
- `store_id` → [store](store.md).store_id (`customer_store_id_fkey`)