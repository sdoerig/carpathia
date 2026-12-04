# public::pagila;;address

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| address | text | NOT NULL |  | address_not_null |
| address2 | text | — |  |  |
| address_id | integer | NOT NULL | nextval('address_address_id_seq'::regclass) | address_id_not_null, address_pkey |
| city_id | integer | NOT NULL |  | city_id_not_null, address_city_id_fkey |
| district | text | NOT NULL |  | district_not_null |
| last_update | timestamp with time zone | NOT NULL | now() | last_update_not_null |
| phone | text | NOT NULL |  | phone_not_null |
| postal_code | text | — |  |  |


## Referenced tables


- `city_id` → [city](city.md).city_id (`address_city_id_fkey`)