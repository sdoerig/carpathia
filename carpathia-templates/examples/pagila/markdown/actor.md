# public::pagila;;actor

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| actor_id | integer | NOT NULL | nextval('actor_actor_id_seq'::regclass) | actor_id_not_null, actor_pkey |
| first_name | text | NOT NULL |  | first_name_not_null |
| last_name | text | NOT NULL |  | last_name_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |


## Referenced tables


*Keine Fremdschlüssel.