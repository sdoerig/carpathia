
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use use chrono::{DateTime, Utc};;
use use rust_decimal::Decimal;;

#[derive(Debug, Clone, FromRow)]
pub struct Payment {
    pub amount: Decimal,
    pub customer_id: u32,
    pub last_update: DateTime<Utc>,
    pub payment_date: DateTime<Utc>,
    pub payment_id: u32,
    pub rental_id: i32,
    pub staff_id: u32
}

impl Payment {

    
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
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE payment SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("amount = ");
        separated.push_bind_unseparated(&self.amount);
        separated.push("customer_id = ");
        separated.push_bind_unseparated(&self.customer_id);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);
        separated.push("payment_date = ");
        separated.push_bind_unseparated(&self.payment_date);
        separated.push("rental_id = ");
        separated.push_bind_unseparated(&self.rental_id);
        separated.push("staff_id = ");
        separated.push_bind_unseparated(&self.staff_id);

        qb.push(" WHERE ");
        let mut first_pk = true;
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
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM payment WHERE ");
        
        let mut first_pk = true;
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


pub struct PaymentInsertBuilder {
    pub amount: Option<Decimal>,
    pub customer_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>,
    pub payment_date: Option<DateTime<Utc>>,
    pub rental_id: Option<i32>,
    pub staff_id: Option<u32>,
}

impl PaymentInsertBuilder {
    pub fn new() -> Self {
        Self {
            amount: None,
            customer_id: None,
            last_update: None,
            payment_date: None,
            rental_id: None,
            staff_id: None,
        }
    }
    pub fn amount(mut self, value: Decimal) -> Self {
        self.amount = Some(value);
        self
    }
    pub fn customer_id(mut self, value: u32) -> Self {
        self.customer_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn payment_date(mut self, value: DateTime<Utc>) -> Self {
        self.payment_date = Some(value);
        self
    }
    pub fn rental_id(mut self, value: i32) -> Self {
        self.rental_id = Some(value);
        self
    }
    pub fn staff_id(mut self, value: u32) -> Self {
        self.staff_id = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Payment> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO payment (");
        
        let mut separated = qb.separated(", ");
        if self.amount.is_some() {
            separated.push("amount");
        }
        if self.customer_id.is_some() {
            separated.push("customer_id");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }
        if self.payment_date.is_some() {
            separated.push("payment_date");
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
        if let Some(ref val) = self.last_update {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.payment_date {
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

        let query = qb.build_query_as::<Payment>();
        query.fetch_one(pool).await
    }
}


pub struct PaymentFilter {
    pub amount: Option<Decimal>,
    pub customer_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>,
    pub payment_date: Option<DateTime<Utc>>,
    pub payment_id: Option<u32>,
    pub rental_id: Option<i32>,
    pub staff_id: Option<u32>
}

impl PaymentFilter {

    pub fn new() -> Self {
        Self {
            amount: None,
            customer_id: None,
            last_update: None,
            payment_date: None,
            payment_id: None,
            rental_id: None,
            staff_id: None
        }
    }
    pub fn amount(mut self, value: Decimal) -> Self {
        self.amount = Some(value);
        self
    }
    pub fn customer_id(mut self, value: u32) -> Self {
        self.customer_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn payment_date(mut self, value: DateTime<Utc>) -> Self {
        self.payment_date = Some(value);
        self
    }
    pub fn payment_id(mut self, value: u32) -> Self {
        self.payment_id = Some(value);
        self
    }
    pub fn rental_id(mut self, value: i32) -> Self {
        self.rental_id = Some(value);
        self
    }
    pub fn staff_id(mut self, value: u32) -> Self {
        self.staff_id = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Payment>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM payment");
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

        let query = qb.build_query_as::<Payment>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM payment");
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