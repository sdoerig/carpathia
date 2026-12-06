# public::pagila::city

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| city | text | NOT NULL |  | NotNull city_not_null |
| city_id | integer | NOT NULL | nextval('city_city_id_seq'::regclass) | NotNull city_id_not_null, PrimaryKey city_pkey |
| country_id | integer | NOT NULL |  | ForeignKey city_country_id_fkey, NotNull country_id_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |


## Referenced tables


- `country_id` → [country](country.md).country_id (`city_country_id_fkey`)