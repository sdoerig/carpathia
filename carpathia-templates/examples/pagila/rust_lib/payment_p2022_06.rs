
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow)]
pub struct Payment_p2022_06 {
    pub amount: numeric(5,2),
    pub customer_id: i32,
    pub payment_date: DateTime<Utc>,
    pub payment_id: i32,
    pub rental_id: i32,
    pub staff_id: i32
}

impl Payment_p2022_06 {

    
    pub async fn customer(&self, pool: &PgPool)
        -> sqlx::Result<Customer>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM customer WHERE ");
        
        
        
        qb.push("customer_id = ");
        qb.push_bind(self.customer_id);

        let query = qb.build_query_as::<Customer>();
        query.fetch_one(pool).await
    }
    pub async fn rental(&self, pool: &PgPool)
        -> sqlx::Result<Rental>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM rental WHERE ");
        
        
        
        qb.push("rental_id = ");
        qb.push_bind(self.rental_id);

        let query = qb.build_query_as::<Rental>();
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
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE payment_p2022_06 SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("amount = ");
        separated.push_bind_unseparated(&self.amount);
        separated.push("customer_id = ");
        separated.push_bind_unseparated(&self.customer_id);
        separated.push("rental_id = ");
        separated.push_bind_unseparated(&self.rental_id);
        separated.push("staff_id = ");
        separated.push_bind_unseparated(&self.staff_id);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("payment_date = ");
        qb.push_bind(&self.payment_date);
        first_pk = false;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("payment_id = ");
        qb.push_bind(&self.payment_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM payment_p2022_06 WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("payment_date = ");
        qb.push_bind(&self.payment_date);
        first_pk = false;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("payment_id = ");
        qb.push_bind(&self.payment_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct Payment_p2022_06InsertBuilder {
    pub amount: Option<numeric(5,2)>,
    pub customer_id: Option<i32>,
    pub rental_id: Option<i32>,
    pub staff_id: Option<i32>,
}

impl Payment_p2022_06InsertBuilder {
    pub fn new() -> Self {
        Self {
            amount: None,
            customer_id: None,
            rental_id: None,
            staff_id: None,
        }
    }
    pub fn amount(mut self, value: numeric(5,2)) -> Self {
        self.amount = Some(value);
        self
    }
    pub fn customer_id(mut self, value: i32) -> Self {
        self.customer_id = Some(value);
        self
    }
    pub fn rental_id(mut self, value: i32) -> Self {
        self.rental_id = Some(value);
        self
    }
    pub fn staff_id(mut self, value: i32) -> Self {
        self.staff_id = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Payment_p2022_06> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO payment_p2022_06 (");
        
        let mut separated = qb.separated(", ");
        if self.amount.is_some() {
            separated.push("amount");
        }
        if self.customer_id.is_some() {
            separated.push("customer_id");
        }
        if self.rental_id.is_some() {
            separated.push("rental_id");
        }
        if self.staff_id.is_some() {
            separated.push("staff_id");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.amount {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.customer_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.rental_id {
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

        let query = qb.build_query_as::<Payment_p2022_06>();
        query.fetch_one(pool).await
    }
}


pub struct Payment_p2022_06Filter {
    pub amount: Option<numeric(5,2)>,
    pub customer_id: Option<i32>,
    pub payment_date: Option<DateTime<Utc>>,
    pub payment_id: Option<i32>,
    pub rental_id: Option<i32>,
    pub staff_id: Option<i32>
}

impl Payment_p2022_06Filter {

    pub fn new() -> Self {
        Self {
            amount: None,
            customer_id: None,
            payment_date: None,
            payment_id: None,
            rental_id: None,
            staff_id: None
        }
    }
    pub fn amount(mut self, value: numeric(5,2)) -> Self {
        self.amount = Some(value);
        self
    }
    pub fn customer_id(mut self, value: i32) -> Self {
        self.customer_id = Some(value);
        self
    }
    pub fn payment_date(mut self, value: DateTime<Utc>) -> Self {
        self.payment_date = Some(value);
        self
    }
    pub fn payment_id(mut self, value: i32) -> Self {
        self.payment_id = Some(value);
        self
    }
    pub fn rental_id(mut self, value: i32) -> Self {
        self.rental_id = Some(value);
        self
    }
    pub fn staff_id(mut self, value: i32) -> Self {
        self.staff_id = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Payment_p2022_06>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM payment_p2022_06");
        let mut first = true;
        if self.amount.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("amount = ");
            qb.push_bind(self.amount.as_ref().unwrap());
        }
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
        if self.payment_date.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("payment_date = ");
            qb.push_bind(self.payment_date.as_ref().unwrap());
        }
        if self.payment_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("payment_id = ");
            qb.push_bind(self.payment_id.as_ref().unwrap());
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

        let query = qb.build_query_as::<Payment_p2022_06>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM payment_p2022_06");
        let mut first = true;
        if self.amount.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("amount = ");
            qb.push_bind(self.amount.as_ref().unwrap());
        }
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
        if self.payment_date.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("payment_date = ");
            qb.push_bind(self.payment_date.as_ref().unwrap());
        }
        if self.payment_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("payment_id = ");
            qb.push_bind(self.payment_id.as_ref().unwrap());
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