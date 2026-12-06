# public::pagila::film_category

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| category_id | integer | NOT NULL |  | PrimaryKey film_category_pkey, NotNull category_id_not_null, ForeignKey film_category_category_id_fkey |
| film_id | integer | NOT NULL |  | ForeignKey film_category_film_id_fkey, NotNull film_id_not_null, PrimaryKey film_category_pkey |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |


## Referenced tables


- `category_id` → [category](category.md).category_id (`film_category_category_id_fkey`)
- `film_id` → [film](film.md).film_id (`film_category_film_id_fkey`)