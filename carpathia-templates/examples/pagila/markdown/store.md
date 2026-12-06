# public::pagila::store

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| address_id | integer | NOT NULL |  | NotNull address_id_not_null, ForeignKey store_address_id_fkey |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |
| manager_staff_id | integer | NOT NULL |  | NotNull manager_staff_id_not_null |
| store_id | integer | NOT NULL | nextval('store_store_id_seq'::regclass) | PrimaryKey store_pkey, NotNull store_id_not_null |


## Referenced tables


- `address_id` → [address](address.md).address_id (`store_address_id_fkey`)