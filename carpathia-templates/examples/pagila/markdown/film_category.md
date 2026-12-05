# public::pagila::film_category

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| category_id | integer | NOT NULL |  | category_id_not_null, film_category_category_id_fkey, film_category_pkey |
| film_id | integer | NOT NULL |  | film_category_film_id_fkey, film_id_not_null, film_category_pkey |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |


## Referenced tables


- `category_id` → [category](category.md).category_id (`film_category_category_id_fkey`)
- `film_id` → [film](film.md).film_id (`film_category_film_id_fkey`)