# public::pagila;;film

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| description | text | — |  |  |
| film_id | integer | NOT NULL | nextval('film_film_id_seq'::regclass) | film_id_not_null, film_pkey |
| fulltext | tsvector | NOT NULL |  | fulltext_not_null |
| language_id | integer | NOT NULL |  | film_language_id_fkey, language_id_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |
| length | smallint | — |  |  |
| original_language_id | integer | — |  | film_original_language_id_fkey |
| rating | mpaa_rating | — | 'G'::mpaa_rating |  |
| release_year | year | — |  |  |
| rental_duration | smallint | NOT NULL | 3 | rental_duration_not_null |
| rental_rate | numeric(4,2) | NOT NULL | 4.99 | rental_rate_not_null |
| replacement_cost | numeric(5,2) | NOT NULL | 19.99 | replacement_cost_not_null |
| special_features | text[][1] | — |  |  |
| title | text | NOT NULL |  | title_not_null |


## Referenced tables


- `language_id` → [language](language.md).language_id (`film_language_id_fkey`)
- `original_language_id` → [language](language.md).language_id (`film_original_language_id_fkey`)