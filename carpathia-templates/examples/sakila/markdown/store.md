# sakila::def::store

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| address_id | int(10) unsigned | NOT NULL |  | NotNull fk_store_address, ForeignKey fk_store_address |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |
| manager_staff_id | int(10) unsigned | NOT NULL |  | NotNull idx_unique_manager, ForeignKey fk_store_staff, Unique idx_unique_manager |
| store_id | int(10) unsigned | NOT NULL |  | PrimaryKey PRIMARY, NotNull PRIMARY |


## Referenced tables


- `address_id` → [address](address.md).address_id (`fk_store_address`)
- `manager_staff_id` → [staff](staff.md).staff_id (`fk_store_staff`)