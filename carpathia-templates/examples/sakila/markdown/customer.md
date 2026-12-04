# sakila::def::customer

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| active | tinyint(1) | NOT NULL | 1 |  |
| address_id | int(10) unsigned | NOT NULL |  | fk_customer_address |
| create_date | datetime | NOT NULL |  |  |
| customer_id | int(10) unsigned | NOT NULL |  | PRIMARY |
| email | varchar(50) | — | NULL |  |
| first_name | varchar(45) | NOT NULL |  |  |
| last_name | varchar(45) | NOT NULL |  |  |
| last_update | timestamp | — | current_timestamp() |  |
| store_id | int(10) unsigned | NOT NULL |  | fk_customer_store |


## Referenced tables


- `address_id` → [address](address.md).address_id (`fk_customer_address`)
- `store_id` → [store](store.md).store_id (`fk_customer_store`)