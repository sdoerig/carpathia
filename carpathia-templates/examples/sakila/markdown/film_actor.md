# sakila::def::film_actor

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| actor_id | int(10) unsigned | NOT NULL |  | NotNull PRIMARY, PrimaryKey PRIMARY, ForeignKey fk_film_actor_actor |
| film_id | int(10) unsigned | NOT NULL |  | PrimaryKey PRIMARY, NotNull PRIMARY, ForeignKey fk_film_actor_film |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |


## Referenced tables


- `actor_id` → [actor](actor.md).actor_id (`fk_film_actor_actor`)
- `film_id` → [film](film.md).film_id (`fk_film_actor_film`)