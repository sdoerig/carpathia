# sakila::def::actor

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| actor_id | int(10) unsigned | NOT NULL |  | NotNull PRIMARY, PrimaryKey PRIMARY |
| first_name | varchar | NOT NULL |  | NotNull  |
| last_name | varchar | NOT NULL |  | NotNull  |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |


## Referenced tables


*Keine Fremdschlüssel.