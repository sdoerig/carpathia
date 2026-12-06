# sakila::def::film_category

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| category_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_film_category_category, NotNull PRIMARY, PrimaryKey PRIMARY |
| film_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_film_category_film, PrimaryKey PRIMARY, NotNull PRIMARY |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |


## Referenced tables


- `category_id` → [category](category.md).category_id (`fk_film_category_category`)
- `film_id` → [film](film.md).film_id (`fk_film_category_film`)