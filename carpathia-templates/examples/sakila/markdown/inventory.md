# sakila::def::inventory

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| film_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_inventory_film, NotNull fk_inventory_film |
| inventory_id | int(10) unsigned | NOT NULL |  | NotNull PRIMARY, PrimaryKey PRIMARY |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |
| store_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_inventory_store, NotNull fk_inventory_store |


## Referenced tables


- `film_id` → [film](film.md).film_id (`fk_inventory_film`)
- `store_id` → [store](store.md).store_id (`fk_inventory_store`)