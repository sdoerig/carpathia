# public::pagila::staff

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| active | boolean | NOT NULL | true | active_not_null |
| address_id | integer | NOT NULL |  | address_id_not_null, staff_address_id_fkey |
| email | text | — |  |  |
| first_name | text | NOT NULL |  | first_name_not_null |
| last_name | text | NOT NULL |  | last_name_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |
| password | text | — |  |  |
| picture | bytea | — |  |  |
| staff_id | integer | NOT NULL | nextval('staff_staff_id_seq'::regclass) | staff_pkey, staff_id_not_null |
| store_id | integer | NOT NULL |  | store_id_not_null, staff_store_id_fkey |
| username | text | NOT NULL |  | username_not_null |


## Referenced tables


- `address_id` → [address](address.md).address_id (`staff_address_id_fkey`)
- `store_id` → [store](store.md).store_id (`staff_store_id_fkey`)