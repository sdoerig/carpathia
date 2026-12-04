# public::pagila::inventory

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| film_id | integer | NOT NULL |  | inventory_film_id_fkey, film_id_not_null |
| inventory_id | integer | NOT NULL | nextval('inventory_inventory_id_seq'::regclass) | inventory_pkey, inventory_id_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |
| store_id | integer | NOT NULL |  | store_id_not_null, inventory_store_id_fkey |


## Referenced tables


- `film_id` → [film](film.md).film_id (`inventory_film_id_fkey`)
- `store_id` → [store](store.md).store_id (`inventory_store_id_fkey`)