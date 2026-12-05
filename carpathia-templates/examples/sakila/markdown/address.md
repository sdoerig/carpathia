# sakila::def::address

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| address | varchar | NOT NULL |  |  |
| address2 | varchar | — | NULL |  |
| address_id | int(10) unsigned | NOT NULL |  | PRIMARY, PRIMARY |
| city_id | int(10) unsigned | NOT NULL |  | fk_address_city, fk_address_city |
| district | varchar | NOT NULL |  |  |
| last_update | timestamp | NOT NULL | current_timestamp() |  |
| phone | varchar | NOT NULL |  |  |
| postal_code | varchar | — | NULL |  |


## Referenced tables


- `city_id` → [city](city.md).city_id (`fk_address_city`)