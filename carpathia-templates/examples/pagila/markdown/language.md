# public::pagila::language

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| language_id | integer | NOT NULL | nextval('language_language_id_seq'::regclass) | language_id_not_null, language_pkey |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |
| name | character(20) | NOT NULL |  | name_not_null |


## Referenced tables


*Keine Fremdschlüssel.