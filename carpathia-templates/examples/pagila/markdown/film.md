# public::pagila::film

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| description | text | — |  |  |
| film_id | integer | NOT NULL | nextval('film_film_id_seq'::regclass) | NotNull film_id_not_null, PrimaryKey film_pkey |
| fulltext | tsvector | NOT NULL |  | NotNull fulltext_not_null |
| language_id | integer | NOT NULL |  | ForeignKey film_language_id_fkey, NotNull language_id_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |
| length | smallint | — |  |  |
| original_language_id | integer | — |  | ForeignKey film_original_language_id_fkey |
| rating | mpaa_rating | — | 'G'::mpaa_rating |  |
| release_year | year | — |  |  |
| rental_duration | smallint | NOT NULL | 3 | NotNull rental_duration_not_null |
| rental_rate | numeric(4,2) | NOT NULL | 4.99 | NotNull rental_rate_not_null |
| replacement_cost | numeric(5,2) | NOT NULL | 19.99 | NotNull replacement_cost_not_null |
| special_features | text[][1] | — |  |  |
| title | text | NOT NULL |  | NotNull title_not_null |


## Referenced tables


- `language_id` → [language](language.md).language_id (`film_language_id_fkey`)
- `original_language_id` → [language](language.md).language_id (`film_original_language_id_fkey`)