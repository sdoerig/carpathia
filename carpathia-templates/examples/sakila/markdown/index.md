# Database sakila::def

> 17 Tables and 7 Views 

## Tables

| Name | Type | Columns | PrimaryKey | ForeignKey |
|------|-----|---------|-----------------|-----------------|
| [actor](actor.md) | BaseTable | 4 | actor_id |  |
| [address](address.md) | BaseTable | 8 | address_id | city_id → city |
| [category](category.md) | BaseTable | 3 | category_id |  |
| [city](city.md) | BaseTable | 4 | city_id | country_id → country |
| [country](country.md) | BaseTable | 3 | country_id |  |
| [customer](customer.md) | BaseTable | 9 | customer_id | address_id → address, store_id → store |
| [film](film.md) | BaseTable | 13 | film_id | language_id → language, original_language_id → language |
| [film_actor](film_actor.md) | BaseTable | 3 | actor_id, film_id | actor_id → actor, film_id → film |
| [film_category](film_category.md) | BaseTable | 3 | category_id, film_id | category_id → category, film_id → film |
| [film_text](film_text.md) | BaseTable | 3 | film_id |  |
| [inventory](inventory.md) | BaseTable | 4 | inventory_id | film_id → film, store_id → store |
| [language](language.md) | BaseTable | 3 | language_id |  |
| [payment](payment.md) | BaseTable | 7 | payment_id | customer_id → customer, rental_id → rental, staff_id → staff |
| [personen](personen.md) | BaseTable | 3 | id |  |
| [rental](rental.md) | BaseTable | 7 | rental_id | customer_id → customer, inventory_id → inventory, staff_id → staff |
| [staff](staff.md) | BaseTable | 11 | staff_id | address_id → address, store_id → store |
| [store](store.md) | BaseTable | 4 | store_id | address_id → address, manager_staff_id → staff |


## Views

| Name | Type | Columns |
|------|-----|---------|
| [actor_info](actor_info.md) | View | 4 |
| [customer_list](customer_list.md) | View | 9 |
| [film_list](film_list.md) | View | 8 |
| [nicer_but_slower_film_list](nicer_but_slower_film_list.md) | View | 8 |
| [sales_by_film_category](sales_by_film_category.md) | View | 2 |
| [sales_by_store](sales_by_store.md) | View | 3 |
| [staff_list](staff_list.md) | View | 8 |


## Relations

- [address](address.md).city_id → [city](city.md).city_id
- [city](city.md).country_id → [country](country.md).country_id
- [customer](customer.md).address_id → [address](address.md).address_id
- [customer](customer.md).store_id → [store](store.md).store_id
- [film](film.md).language_id → [language](language.md).language_id
- [film](film.md).original_language_id → [language](language.md).language_id
- [film_actor](film_actor.md).actor_id → [actor](actor.md).actor_id
- [film_actor](film_actor.md).film_id → [film](film.md).film_id
- [film_category](film_category.md).category_id → [category](category.md).category_id
- [film_category](film_category.md).film_id → [film](film.md).film_id
- [inventory](inventory.md).film_id → [film](film.md).film_id
- [inventory](inventory.md).store_id → [store](store.md).store_id
- [payment](payment.md).customer_id → [customer](customer.md).customer_id
- [payment](payment.md).rental_id → [rental](rental.md).rental_id
- [payment](payment.md).staff_id → [staff](staff.md).staff_id
- [rental](rental.md).customer_id → [customer](customer.md).customer_id
- [rental](rental.md).inventory_id → [inventory](inventory.md).inventory_id
- [rental](rental.md).staff_id → [staff](staff.md).staff_id
- [staff](staff.md).address_id → [address](address.md).address_id
- [staff](staff.md).store_id → [store](store.md).store_id
- [store](store.md).address_id → [address](address.md).address_id
- [store](store.md).manager_staff_id → [staff](staff.md).staff_id
