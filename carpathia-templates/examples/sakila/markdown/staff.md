# sakila::def::staff

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| active | tinyint(1) | NOT NULL | 1 | NotNull  |
| address_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_staff_address, NotNull fk_staff_address |
| email | varchar | — | NULL |  |
| first_name | varchar | NOT NULL |  | NotNull  |
| last_name | varchar | NOT NULL |  | NotNull  |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |
| password | varchar | — | NULL |  |
| picture | mediumblob | — | NULL |  |
| staff_id | int(10) unsigned | NOT NULL |  | NotNull PRIMARY, PrimaryKey PRIMARY |
| store_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_staff_store, NotNull fk_staff_store |
| username | varchar | NOT NULL |  | NotNull  |


## Referenced tables


- `address_id` → [address](address.md).address_id (`fk_staff_address`)
- `store_id` → [store](store.md).store_id (`fk_staff_store`)