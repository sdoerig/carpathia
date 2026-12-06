# public::pagila::actor

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| actor_id | integer | NOT NULL | nextval('actor_actor_id_seq'::regclass) | NotNull actor_id_not_null, PrimaryKey actor_pkey |
| first_name | text | NOT NULL |  | NotNull first_name_not_null |
| last_name | text | NOT NULL |  | NotNull last_name_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |


## Referenced tables


*Keine Fremdschlüssel.