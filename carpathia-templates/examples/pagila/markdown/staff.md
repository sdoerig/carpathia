# public::pagila::staff

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| active | boolean | NOT NULL | true | NotNull active_not_null |
| address_id | integer | NOT NULL |  | NotNull address_id_not_null, ForeignKey staff_address_id_fkey |
| email | text | — |  |  |
| first_name | text | NOT NULL |  | NotNull first_name_not_null |
| last_name | text | NOT NULL |  | NotNull last_name_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |
| password | text | — |  |  |
| picture | bytea | — |  |  |
| staff_id | integer | NOT NULL | nextval('staff_staff_id_seq'::regclass) | NotNull staff_id_not_null, PrimaryKey staff_pkey |
| store_id | integer | NOT NULL |  | ForeignKey staff_store_id_fkey, NotNull store_id_not_null |
| username | text | NOT NULL |  | NotNull username_not_null |


## Referenced tables


- `address_id` → [address](address.md).address_id (`staff_address_id_fkey`)
- `store_id` → [store](store.md).store_id (`staff_store_id_fkey`)