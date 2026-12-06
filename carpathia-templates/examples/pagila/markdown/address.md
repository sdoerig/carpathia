# public::pagila::address

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| address | text | NOT NULL |  | NotNull address_not_null |
| address2 | text | — |  |  |
| address_id | integer | NOT NULL | nextval('address_address_id_seq'::regclass) | PrimaryKey address_pkey, NotNull address_id_not_null |
| city_id | integer | NOT NULL |  | ForeignKey address_city_id_fkey, NotNull city_id_not_null |
| district | text | NOT NULL |  | NotNull district_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | NotNull last_update_not_null |
| phone | text | NOT NULL |  | NotNull phone_not_null |
| postal_code | text | — |  |  |


## Referenced tables


- `city_id` → [city](city.md).city_id (`address_city_id_fkey`)