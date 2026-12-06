# public::pagila::film_actor

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| actor_id | integer | NOT NULL |  | NotNull actor_id_not_null, PrimaryKey film_actor_pkey, ForeignKey film_actor_actor_id_fkey |
| film_id | integer | NOT NULL |  | NotNull film_id_not_null, ForeignKey film_actor_film_id_fkey, PrimaryKey film_actor_pkey |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |


## Referenced tables


- `actor_id` → [actor](actor.md).actor_id (`film_actor_actor_id_fkey`)
- `film_id` → [film](film.md).film_id (`film_actor_film_id_fkey`)