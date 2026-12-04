# sakila::def::address

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| address | varchar(50) | NOT NULL |  |  |
| address2 | varchar(50) | — | NULL |  |
| address_id | int(10) unsigned | NOT NULL |  | PRIMARY |
| city_id | int(10) unsigned | NOT NULL |  | fk_address_city |
| district | varchar(20) | NOT NULL |  |  |
| last_update | timestamp | NOT NULL | current_timestamp() |  |
| phone | varchar(20) | NOT NULL |  |  |
| postal_code | varchar(10) | — | NULL |  |


## Referenced tables


- `city_id` → [city](city.md).city_id (`fk_address_city`)