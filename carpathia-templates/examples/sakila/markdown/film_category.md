# sakila::def::film_category

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| category_id | int(10) unsigned | NOT NULL |  | PRIMARY, fk_film_category_category, PRIMARY |
| film_id | int(10) unsigned | NOT NULL |  | fk_film_category_film, PRIMARY, PRIMARY |
| last_update | timestamp | NOT NULL | current_timestamp() |  |


## Referenced tables


- `category_id` → [category](category.md).category_id (`fk_film_category_category`)
- `film_id` → [film](film.md).film_id (`fk_film_category_film`)