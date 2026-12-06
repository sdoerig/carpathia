# sakila::def::customer

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| active | tinyint(1) | NOT NULL | 1 | NotNull  |
| address_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_customer_address, NotNull fk_customer_address |
| create_date | datetime | NOT NULL |  | NotNull  |
| customer_id | int(10) unsigned | NOT NULL |  | PrimaryKey PRIMARY, NotNull PRIMARY |
| email | varchar | — | NULL |  |
| first_name | varchar | NOT NULL |  | NotNull  |
| last_name | varchar | NOT NULL |  | NotNull  |
| last_update | timestamp | — | current_timestamp() |  |
| store_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_customer_store, NotNull fk_customer_store |


## Referenced tables


- `address_id` → [address](address.md).address_id (`fk_customer_address`)
- `store_id` → [store](store.md).store_id (`fk_customer_store`)