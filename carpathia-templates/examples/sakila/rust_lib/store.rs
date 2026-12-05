
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow)]
pub struct Store {
    pub address_id: u32,
    pub last_update: DateTime<Utc>,
    pub manager_staff_id: u32,
    pub store_id: u32
}

impl Store {

    
    pub async fn address(&self, pool: &PgPool)
        -> sqlx::Result<Address>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM address WHERE ");
        
        
        
        qb.push("address_id = ");
        qb.push_bind(self.address_id);

        let query = qb.build_query_as::<Address>();
        query.fetch_one(pool).await
    }
    pub async fn staff(&self, pool: &PgPool)
        -> sqlx::Result<Staff>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM staff WHERE ");
        
        
        
        qb.push("staff_id = ");
        qb.push_bind(self.manager_staff_id);

        let query = qb.build_query_as::<Staff>();
        query.fetch_one(pool).await
    }

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE store SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("address_id = ");
        separated.push_bind_unseparated(&self.address_id);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);
        separated.push("manager_staff_id = ");
        separated.push_bind_unseparated(&self.manager_staff_id);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("store_id = ");
        qb.push_bind(&self.store_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM store WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("store_id = ");
        qb.push_bind(&self.store_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct StoreInsertBuilder {
    pub address_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>,
    pub manager_staff_id: Option<u32>,
}

impl StoreInsertBuilder {
    pub fn new() -> Self {
        Self {
            address_id: None,
            last_update: None,
            manager_staff_id: None,
        }
    }
    pub fn address_id(mut self, value: u32) -> Self {
        self.address_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn manager_staff_id(mut self, value: u32) -> Self {
        self.manager_staff_id = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Store> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO store (");
        
        let mut separated = qb.separated(", ");
        if self.address_id.is_some() {
            separated.push("address_id");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }
        if self.manager_staff_id.is_some() {
            separated.push("manager_staff_id");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.address_id {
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
        if let Some(ref val) = self.manager_staff_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Store>();
        query.fetch_one(pool).await
    }
}


pub struct StoreFilter {
    pub address_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>,
    pub manager_staff_id: Option<u32>,
    pub store_id: Option<u32>
}

impl StoreFilter {

    pub fn new() -> Self {
        Self {
            address_id: None,
            last_update: None,
            manager_staff_id: None,
            store_id: None
        }
    }
    pub fn address_id(mut self, value: u32) -> Self {
        self.address_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn manager_staff_id(mut self, value: u32) -> Self {
        self.manager_staff_id = Some(value);
        self
    }
    pub fn store_id(mut self, value: u32) -> Self {
        self.store_id = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Store>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM store");
        let mut first = true;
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
        if self.manager_staff_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("manager_staff_id = ");
            qb.push_bind(self.manager_staff_id.as_ref().unwrap());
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

        let query = qb.build_query_as::<Store>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM store");
        let mut first = true;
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
        if self.manager_staff_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("manager_staff_id = ");
            qb.push_bind(self.manager_staff_id.as_ref().unwrap());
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