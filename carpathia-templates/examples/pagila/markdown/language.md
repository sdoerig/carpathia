# public::pagila::language

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| language_id | integer | NOT NULL | nextval('language_language_id_seq'::regclass) | PrimaryKey language_pkey, NotNull language_id_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |
| name | character(20) | NOT NULL |  | NotNull name_not_null |


## Referenced tables


*Keine Fremdschlüssel.