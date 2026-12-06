# public::pagila::country

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| country | text | NOT NULL |  | NotNull country_not_null |
| country_id | integer | NOT NULL | nextval('country_country_id_seq'::regclass) | NotNull country_id_not_null, PrimaryKey country_pkey |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |


## Referenced tables


*Keine Fremdschlüssel.