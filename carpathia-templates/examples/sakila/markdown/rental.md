# sakila::def::rental

BaseTable

## Columns

| Column | Typ | NULL | Default | Constraints |
|--------|-----|------|---------|-------------|
| customer_id | int(10) unsigned | NOT NULL |  | rental_date |
| inventory_id | int(10) unsigned | NOT NULL |  | rental_date |
| last_update | timestamp | NOT NULL | current_timestamp() |  |
| rental_date | datetime | NOT NULL |  | rental_date |
| rental_id | int(11) | NOT NULL |  | PRIMARY |
| return_date | datetime | — | NULL |  |
| staff_id | int(10) unsigned | NOT NULL |  | fk_rental_staff |


## Referenced tables


- `staff_id` → [staff](staff.md).staff_id (`fk_rental_staff`)