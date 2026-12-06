# sakila::def::city

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| city | varchar | NOT NULL |  | NotNull  |
| city_id | int(10) unsigned | NOT NULL |  | PrimaryKey PRIMARY, NotNull PRIMARY |
| country_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_city_country, NotNull fk_city_country |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |


## Referenced tables


- `country_id` → [country](country.md).country_id (`fk_city_country`)