# sakila::def::city

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| city | varchar | NOT NULL |  |  |
| city_id | int(10) unsigned | NOT NULL |  | PRIMARY, PRIMARY |
| country_id | int(10) unsigned | NOT NULL |  | fk_city_country, fk_city_country |
| last_update | timestamp | NOT NULL | current_timestamp() |  |


## Referenced tables


- `country_id` → [country](country.md).country_id (`fk_city_country`)