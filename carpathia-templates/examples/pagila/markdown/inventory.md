# public::pagila::inventory

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| film_id | integer | NOT NULL |  | ForeignKey inventory_film_id_fkey, NotNull film_id_not_null |
| inventory_id | integer | NOT NULL | nextval('inventory_inventory_id_seq'::regclass) | NotNull inventory_id_not_null, PrimaryKey inventory_pkey |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |
| store_id | integer | NOT NULL |  | ForeignKey inventory_store_id_fkey, NotNull store_id_not_null |


## Referenced tables


- `film_id` → [film](film.md).film_id (`inventory_film_id_fkey`)
- `store_id` → [store](store.md).store_id (`inventory_store_id_fkey`)