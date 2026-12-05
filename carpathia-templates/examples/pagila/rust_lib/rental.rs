
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow)]
pub struct Rental {
    pub customer_id: i32,
    pub inventory_id: i32,
    pub last_update: DateTime<Utc>,
    pub rental_date: DateTime<Utc>,
    pub rental_id: i32,
    pub return_date: DateTime<Utc>,
    pub staff_id: i32
}

impl Rental {

    
    pub async fn customer(&self, pool: &PgPool)
        -> sqlx::Result<Customer>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM customer WHERE ");
        
        
        
        qb.push("customer_id = ");
        qb.push_bind(self.customer_id);

        let query = qb.build_query_as::<Customer>();
        query.fetch_one(pool).await
    }
    pub async fn inventory(&self, pool: &PgPool)
        -> sqlx::Result<Inventory>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM inventory WHERE ");
        
        
        
        qb.push("inventory_id = ");
        qb.push_bind(self.inventory_id);

        let query = qb.build_query_as::<Inventory>();
        query.fetch_one(pool).await
    }
    pub async fn staff(&self, pool: &PgPool)
        -> sqlx::Result<Staff>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM staff WHERE ");
        
        
        
        qb.push("staff_id = ");
        qb.push_bind(self.staff_id);

        let query = qb.build_query_as::<Staff>();
        query.fetch_one(pool).await
    }

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE rental SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("customer_id = ");
        separated.push_bind_unseparated(&self.customer_id);
        separated.push("inventory_id = ");
        separated.push_bind_unseparated(&self.inventory_id);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);
        separated.push("rental_date = ");
        separated.push_bind_unseparated(&self.rental_date);
        separated.push("return_date = ");
        separated.push_bind_unseparated(&self.return_date);
        separated.push("staff_id = ");
        separated.push_bind_unseparated(&self.staff_id);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("rental_id = ");
        qb.push_bind(&self.rental_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM rental WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("rental_id = ");
        qb.push_bind(&self.rental_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct RentalInsertBuilder {
    pub customer_id: Option<i32>,
    pub inventory_id: Option<i32>,
    pub last_update: Option<DateTime<Utc>>,
    pub rental_date: Option<DateTime<Utc>>,
    pub return_date: Option<DateTime<Utc>>,
    pub staff_id: Option<i32>,
}

impl RentalInsertBuilder {
    pub fn new() -> Self {
        Self {
            customer_id: None,
            inventory_id: None,
            last_update: None,
            rental_date: None,
            return_date: None,
            staff_id: None,
        }
    }
    pub fn customer_id(mut self, value: i32) -> Self {
        self.customer_id = Some(value);
        self
    }
    pub fn inventory_id(mut self, value: i32) -> Self {
        self.inventory_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn rental_date(mut self, value: DateTime<Utc>) -> Self {
        self.rental_date = Some(value);
        self
    }
    pub fn return_date(mut self, value: DateTime<Utc>) -> Self {
        self.return_date = Some(value);
        self
    }
    pub fn staff_id(mut self, value: i32) -> Self {
        self.staff_id = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Rental> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO rental (");
        
        let mut separated = qb.separated(", ");
        if self.customer_id.is_some() {
            separated.push("customer_id");
        }
        if self.inventory_id.is_some() {
            separated.push("inventory_id");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }
        if self.rental_date.is_some() {
            separated.push("rental_date");
        }
        if self.return_date.is_some() {
            separated.push("return_date");
        }
        if self.staff_id.is_some() {
            separated.push("staff_id");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.customer_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.inventory_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.last_update {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.rental_date {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.return_date {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.staff_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Rental>();
        query.fetch_one(pool).await
    }
}


pub struct RentalFilter {
    pub customer_id: Option<i32>,
    pub inventory_id: Option<i32>,
    pub last_update: Option<DateTime<Utc>>,
    pub rental_date: Option<DateTime<Utc>>,
    pub rental_id: Option<i32>,
    pub return_date: Option<DateTime<Utc>>,
    pub staff_id: Option<i32>
}

impl RentalFilter {

    pub fn new() -> Self {
        Self {
            customer_id: None,
            inventory_id: None,
            last_update: None,
            rental_date: None,
            rental_id: None,
            return_date: None,
            staff_id: None
        }
    }
    pub fn customer_id(mut self, value: i32) -> Self {
        self.customer_id = Some(value);
        self
    }
    pub fn inventory_id(mut self, value: i32) -> Self {
        self.inventory_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn rental_date(mut self, value: DateTime<Utc>) -> Self {
        self.rental_date = Some(value);
        self
    }
    pub fn rental_id(mut self, value: i32) -> Self {
        self.rental_id = Some(value);
        self
    }
    pub fn return_date(mut self, value: DateTime<Utc>) -> Self {
        self.return_date = Some(value);
        self
    }
    pub fn staff_id(mut self, value: i32) -> Self {
        self.staff_id = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Rental>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM rental");
        let mut first = true;
        if self.customer_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("customer_id = ");
            qb.push_bind(self.customer_id.as_ref().unwrap());
        }
        if self.inventory_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("inventory_id = ");
            qb.push_bind(self.inventory_id.as_ref().unwrap());
        }
        if self.last_update.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("last_update = ");
            qb.push_bind(self.last_update.as_ref().unwrap());
        }
        if self.rental_date.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("rental_date = ");
            qb.push_bind(self.rental_date.as_ref().unwrap());
        }
        if self.rental_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("rental_id = ");
            qb.push_bind(self.rental_id.as_ref().unwrap());
        }
        if self.return_date.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("return_date = ");
            qb.push_bind(self.return_date.as_ref().unwrap());
        }
        if self.staff_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("staff_id = ");
            qb.push_bind(self.staff_id.as_ref().unwrap());
        }

        let query = qb.build_query_as::<Rental>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM rental");
        let mut first = true;
        if self.customer_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("customer_id = ");
            qb.push_bind(self.customer_id.as_ref().unwrap());
        }
        if self.inventory_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("inventory_id = ");
            qb.push_bind(self.inventory_id.as_ref().unwrap());
        }
        if self.last_update.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("last_update = ");
            qb.push_bind(self.last_update.as_ref().unwrap());
        }
        if self.rental_date.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("rental_date = ");
            qb.push_bind(self.rental_date.as_ref().unwrap());
        }
        if self.rental_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("rental_id = ");
            qb.push_bind(self.rental_id.as_ref().unwrap());
        }
        if self.return_date.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("return_date = ");
            qb.push_bind(self.return_date.as_ref().unwrap());
        }
        if self.staff_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("staff_id = ");
            qb.push_bind(self.staff_id.as_ref().unwrap());
        }

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}