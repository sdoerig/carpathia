# public::pagila;;payment_p2022_07

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| amount | numeric(5,2) | NOT NULL |  | amount_not_null |
| customer_id | integer | NOT NULL |  | customer_id_not_null |
| payment_date | timestamp with time zone | NOT NULL |  | payment_date_not_null, payment_p2022_07_pkey |
| payment_id | integer | NOT NULL | nextval('payment_payment_id_seq'::regclass) | payment_p2022_07_pkey, payment_id_not_null |
| rental_id | integer | NOT NULL |  | rental_id_not_null |
| staff_id | integer | NOT NULL |  | staff_id_not_null |


## Referenced tables


*Keine Fremdschlüssel.