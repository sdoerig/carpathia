# public::pagila;;country

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| country | text | NOT NULL |  | country_not_null |
| country_id | integer | NOT NULL | nextval('country_country_id_seq'::regclass) | country_id_not_null, country_pkey |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |


## Referenced tables


*Keine Fremdschlüssel.