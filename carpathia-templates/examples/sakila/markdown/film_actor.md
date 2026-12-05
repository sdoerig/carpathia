# sakila::def::film_actor

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| actor_id | int(10) unsigned | NOT NULL |  | PRIMARY, PRIMARY, fk_film_actor_actor |
| film_id | int(10) unsigned | NOT NULL |  | fk_film_actor_film, PRIMARY, PRIMARY |
| last_update | timestamp | NOT NULL | current_timestamp() |  |


## Referenced tables


- `actor_id` → [actor](actor.md).actor_id (`fk_film_actor_actor`)
- `film_id` → [film](film.md).film_id (`fk_film_actor_film`)