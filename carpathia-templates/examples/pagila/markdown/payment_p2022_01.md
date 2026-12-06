# public::pagila::payment_p2022_01

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| amount | numeric(5,2) | NOT NULL |  | NotNull amount_not_null |
| customer_id | integer | NOT NULL |  | NotNull customer_id_not_null, ForeignKey payment_p2022_01_customer_id_fkey |
| payment_date | timestamp with time zone | NOT NULL |  | PrimaryKey payment_p2022_01_pkey, NotNull payment_date_not_null |
| payment_id | integer | NOT NULL | nextval('payment_payment_id_seq'::regclass) | NotNull payment_id_not_null, PrimaryKey payment_p2022_01_pkey |
| rental_id | integer | NOT NULL |  | NotNull rental_id_not_null, ForeignKey payment_p2022_01_rental_id_fkey |
| staff_id | integer | NOT NULL |  | ForeignKey payment_p2022_01_staff_id_fkey, NotNull staff_id_not_null |


## Referenced tables


- `customer_id` → [customer](customer.md).customer_id (`payment_p2022_01_customer_id_fkey`)
- `rental_id` → [rental](rental.md).rental_id (`payment_p2022_01_rental_id_fkey`)
- `staff_id` → [staff](staff.md).staff_id (`payment_p2022_01_staff_id_fkey`)