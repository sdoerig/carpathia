# sakila::def::film

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| description | text | — | NULL |  |
| film_id | int(10) unsigned | NOT NULL |  | PrimaryKey PRIMARY, NotNull PRIMARY |
| language_id | int(10) unsigned | NOT NULL |  | ForeignKey fk_film_language, NotNull fk_film_language |
| last_update | timestamp | NOT NULL | current_timestamp() | NotNull  |
| length | smallint(5) unsigned | — | NULL |  |
| original_language_id | int(10) unsigned | — | NULL | ForeignKey fk_film_language_original |
| rating | enum('G','PG','PG-13','R','NC-17') | — | 'G' |  |
| release_year | year(4) | — | NULL |  |
| rental_duration | tinyint(3) unsigned | NOT NULL | 3 | NotNull  |
| rental_rate | decimal(4,2) | NOT NULL | 4.99 | NotNull  |
| replacement_cost | decimal(5,2) | NOT NULL | 19.99 | NotNull  |
| special_features | set('Trailers','Commentaries','Deleted Scenes','Behind the Scenes') | — | NULL |  |
| title | varchar | NOT NULL |  | NotNull  |


## Referenced tables


- `language_id` → [language](language.md).language_id (`fk_film_language`)
- `original_language_id` → [language](language.md).language_id (`fk_film_language_original`)