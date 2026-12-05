# sakila::def::store

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| address_id | int(10) unsigned | NOT NULL |  | fk_store_address, fk_store_address |
| last_update | timestamp | NOT NULL | current_timestamp() |  |
| manager_staff_id | int(10) unsigned | NOT NULL |  | idx_unique_manager, fk_store_staff, idx_unique_manager |
| store_id | int(10) unsigned | NOT NULL |  | PRIMARY, PRIMARY |


## Referenced tables


- `address_id` → [address](address.md).address_id (`fk_store_address`)
- `manager_staff_id` → [staff](staff.md).staff_id (`fk_store_staff`)