# sakila::def::staff

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| active | tinyint(1) | NOT NULL | 1 |  |
| address_id | int(10) unsigned | NOT NULL |  | fk_staff_address, fk_staff_address |
| email | varchar | — | NULL |  |
| first_name | varchar | NOT NULL |  |  |
| last_name | varchar | NOT NULL |  |  |
| last_update | timestamp | NOT NULL | current_timestamp() |  |
| password | varchar | — | NULL |  |
| picture | mediumblob | — | NULL |  |
| staff_id | int(10) unsigned | NOT NULL |  | PRIMARY, PRIMARY |
| store_id | int(10) unsigned | NOT NULL |  | fk_staff_store, fk_staff_store |
| username | varchar | NOT NULL |  |  |


## Referenced tables


- `address_id` → [address](address.md).address_id (`fk_staff_address`)
- `store_id` → [store](store.md).store_id (`fk_staff_store`)