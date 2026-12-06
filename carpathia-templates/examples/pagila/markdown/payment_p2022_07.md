# public::pagila::payment_p2022_07

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| amount | numeric(5,2) | NOT NULL |  | NotNull amount_not_null |
| customer_id | integer | NOT NULL |  | NotNull customer_id_not_null |
| payment_date | timestamp with time zone | NOT NULL |  | NotNull payment_date_not_null, PrimaryKey payment_p2022_07_pkey |
| payment_id | integer | NOT NULL | nextval('payment_payment_id_seq'::regclass) | NotNull payment_id_not_null, PrimaryKey payment_p2022_07_pkey |
| rental_id | integer | NOT NULL |  | NotNull rental_id_not_null |
| staff_id | integer | NOT NULL |  | NotNull staff_id_not_null |


## Referenced tables


*Keine Fremdschlüssel.