# public::pagila;;film_actor

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| actor_id | integer | NOT NULL |  | film_actor_pkey, film_actor_actor_id_fkey, actor_id_not_null |
| film_id | integer | NOT NULL |  | film_id_not_null, film_actor_pkey, film_actor_film_id_fkey |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |


## Referenced tables


- `actor_id` → [actor](actor.md).actor_id (`film_actor_actor_id_fkey`)
- `film_id` → [film](film.md).film_id (`film_actor_film_id_fkey`)