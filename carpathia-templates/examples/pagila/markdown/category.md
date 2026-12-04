# public::pagila;;category

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| category_id | integer | NOT NULL | nextval('category_category_id_seq'::regclass) | category_pkey, category_id_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |
| name | text | NOT NULL |  | name_not_null |


## Referenced tables


*Keine Fremdschlüssel.