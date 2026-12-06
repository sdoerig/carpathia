# sakila::def::address

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| address | varchar | NOT NULL |  | NotNull  |
| address2 | varchar | — | NULL |  |
| address_id | int(10) unsigned | NOT NULL |  | NotNull PRIMARY, PrimaryKey PRIMARY |
| city_id | int(10) unsigned | NOT NULL |  | NotNull fk_address_city, ForeignKey fk_address_city |
| district | varchar | NOT NULL |  | NotNull  |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |
| phone | varchar | NOT NULL |  | NotNull  |
| postal_code | varchar | — | NULL |  |


## Referenced tables


- `city_id` → [city](city.md).city_id (`fk_address_city`)