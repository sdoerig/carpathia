
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use chrono::NaiveDate;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow)]
pub struct Customer {
    pub active: i32,
    pub activebool: bool,
    pub address_id: i32,
    pub create_date: NaiveDate,
    pub customer_id: i32,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub last_update: DateTime<Utc>,
    pub store_id: i32
}

impl Customer {

    
    pub async fn address(&self, pool: &PgPool)
        -> sqlx::Result<Address>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM address WHERE ");
        
        
        
        qb.push("address_id = ");
        qb.push_bind(self.address_id);

        let query = qb.build_query_as::<Address>();
        query.fetch_one(pool).await
    }
    pub async fn store(&self, pool: &PgPool)
        -> sqlx::Result<Store>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM store WHERE ");
        
        
        
        qb.push("store_id = ");
        qb.push_bind(self.store_id);

        let query = qb.build_query_as::<Store>();
        query.fetch_one(pool).await
    }

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE customer SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("active = ");
        separated.push_bind_unseparated(&self.active);
        separated.push("activebool = ");
        separated.push_bind_unseparated(&self.activebool);
        separated.push("address_id = ");
        separated.push_bind_unseparated(&self.address_id);
        separated.push("create_date = ");
        separated.push_bind_unseparated(&self.create_date);
        separated.push("email = ");
        separated.push_bind_unseparated(&self.email);
        separated.push("first_name = ");
        separated.push_bind_unseparated(&self.first_name);
        separated.push("last_name = ");
        separated.push_bind_unseparated(&self.last_name);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);
        separated.push("store_id = ");
        separated.push_bind_unseparated(&self.store_id);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("customer_id = ");
        qb.push_bind(&self.customer_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM customer WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("customer_id = ");
        qb.push_bind(&self.customer_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct CustomerInsertBuilder {
    pub active: Option<i32>,
    pub activebool: Option<bool>,
    pub address_id: Option<i32>,
    pub create_date: Option<NaiveDate>,
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub last_update: Option<DateTime<Utc>>,
    pub store_id: Option<i32>,
}

impl CustomerInsertBuilder {
    pub fn new() -> Self {
        Self {
            active: None,
            activebool: None,
            address_id: None,
            create_date: None,
            email: None,
            first_name: None,
            last_name: None,
            last_update: None,
            store_id: None,
        }
    }
    pub fn active(mut self, value: i32) -> Self {
        self.active = Some(value);
        self
    }
    pub fn activebool(mut self, value: bool) -> Self {
        self.activebool = Some(value);
        self
    }
    pub fn address_id(mut self, value: i32) -> Self {
        self.address_id = Some(value);
        self
    }
    pub fn create_date(mut self, value: NaiveDate) -> Self {
        self.create_date = Some(value);
        self
    }
    pub fn email(mut self, value: String) -> Self {
        self.email = Some(value);
        self
    }
    pub fn first_name(mut self, value: String) -> Self {
        self.first_name = Some(value);
        self
    }
    pub fn last_name(mut self, value: String) -> Self {
        self.last_name = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn store_id(mut self, value: i32) -> Self {
        self.store_id = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Customer> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO customer (");
        
        let mut separated = qb.separated(", ");
        if self.active.is_some() {
            separated.push("active");
        }
        if self.activebool.is_some() {
            separated.push("activebool");
        }
        if self.address_id.is_some() {
            separated.push("address_id");
        }
        if self.create_date.is_some() {
            separated.push("create_date");
        }
        if self.email.is_some() {
            separated.push("email");
        }
        if self.first_name.is_some() {
            separated.push("first_name");
        }
        if self.last_name.is_some() {
            separated.push("last_name");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }
        if self.store_id.is_some() {
            separated.push("store_id");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.active {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.activebool {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.address_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.create_date {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.email {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.first_name {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.last_name {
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
        if let Some(ref val) = self.store_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Customer>();
        query.fetch_one(pool).await
    }
}


pub struct CustomerFilter {
    pub active: Option<i32>,
    pub activebool: Option<bool>,
    pub address_id: Option<i32>,
    pub create_date: Option<NaiveDate>,
    pub customer_id: Option<i32>,
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub last_update: Option<DateTime<Utc>>,
    pub store_id: Option<i32>
}

impl CustomerFilter {

    pub fn new() -> Self {
        Self {
            active: None,
            activebool: None,
            address_id: None,
            create_date: None,
            customer_id: None,
            email: None,
            first_name: None,
            last_name: None,
            last_update: None,
            store_id: None
        }
    }
    pub fn active(mut self, value: i32) -> Self {
        self.active = Some(value);
        self
    }
    pub fn activebool(mut self, value: bool) -> Self {
        self.activebool = Some(value);
        self
    }
    pub fn address_id(mut self, value: i32) -> Self {
        self.address_id = Some(value);
        self
    }
    pub fn create_date(mut self, value: NaiveDate) -> Self {
        self.create_date = Some(value);
        self
    }
    pub fn customer_id(mut self, value: i32) -> Self {
        self.customer_id = Some(value);
        self
    }
    pub fn email(mut self, value: String) -> Self {
        self.email = Some(value);
        self
    }
    pub fn first_name(mut self, value: String) -> Self {
        self.first_name = Some(value);
        self
    }
    pub fn last_name(mut self, value: String) -> Self {
        self.last_name = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn store_id(mut self, value: i32) -> Self {
        self.store_id = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Customer>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM customer");
        let mut first = true;
        if self.active.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("active = ");
            qb.push_bind(self.active.as_ref().unwrap());
        }
        if self.activebool.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("activebool = ");
            qb.push_bind(self.activebool.as_ref().unwrap());
        }
        if self.address_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("address_id = ");
            qb.push_bind(self.address_id.as_ref().unwrap());
        }
        if self.create_date.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("create_date = ");
            qb.push_bind(self.create_date.as_ref().unwrap());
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
        if self.email.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("email = ");
            qb.push_bind(self.email.as_ref().unwrap());
        }
        if self.first_name.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("first_name = ");
            qb.push_bind(self.first_name.as_ref().unwrap());
        }
        if self.last_name.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("last_name = ");
            qb.push_bind(self.last_name.as_ref().unwrap());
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
        if self.store_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("store_id = ");
            qb.push_bind(self.store_id.as_ref().unwrap());
        }

        let query = qb.build_query_as::<Customer>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM customer");
        let mut first = true;
        if self.active.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("active = ");
            qb.push_bind(self.active.as_ref().unwrap());
        }
        if self.activebool.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("activebool = ");
            qb.push_bind(self.activebool.as_ref().unwrap());
        }
        if self.address_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("address_id = ");
            qb.push_bind(self.address_id.as_ref().unwrap());
        }
        if self.create_date.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("create_date = ");
            qb.push_bind(self.create_date.as_ref().unwrap());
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
        if self.email.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("email = ");
            qb.push_bind(self.email.as_ref().unwrap());
        }
        if self.first_name.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("first_name = ");
            qb.push_bind(self.first_name.as_ref().unwrap());
        }
        if self.last_name.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("last_name = ");
            qb.push_bind(self.last_name.as_ref().unwrap());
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
        if self.store_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("store_id = ");
            qb.push_bind(self.store_id.as_ref().unwrap());
        }

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}