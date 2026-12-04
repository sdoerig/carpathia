# sakila::def::staff

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| active | tinyint(1) | NOT NULL | 1 |  |
| address_id | int(10) unsigned | NOT NULL |  | fk_staff_address |
| email | varchar(50) | — | NULL |  |
| first_name | varchar(45) | NOT NULL |  |  |
| last_name | varchar(45) | NOT NULL |  |  |
| last_update | timestamp | NOT NULL | current_timestamp() |  |
| password | varchar(40) | — | NULL |  |
| picture | mediumblob | — | NULL |  |
| staff_id | int(10) unsigned | NOT NULL |  | PRIMARY |
| store_id | int(10) unsigned | NOT NULL |  | fk_staff_store |
| username | varchar(16) | NOT NULL |  |  |


## Referenced tables


- `address_id` → [address](address.md).address_id (`fk_staff_address`)
- `store_id` → [store](store.md).store_id (`fk_staff_store`)