
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow)]
pub struct Film_category {
    pub category_id: u32,
    pub film_id: u32,
    pub last_update: DateTime<Utc>
}

impl Film_category {

    
    pub async fn category(&self, pool: &PgPool)
        -> sqlx::Result<Category>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM category WHERE ");
        
        
        
        qb.push("category_id = ");
        qb.push_bind(self.category_id);

        let query = qb.build_query_as::<Category>();
        query.fetch_one(pool).await
    }
    pub async fn film(&self, pool: &PgPool)
        -> sqlx::Result<Film>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM film WHERE ");
        
        
        
        qb.push("film_id = ");
        qb.push_bind(self.film_id);

        let query = qb.build_query_as::<Film>();
        query.fetch_one(pool).await
    }

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE film_category SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("category_id = ");
        separated.push_bind_unseparated(&self.category_id);
        separated.push("film_id = ");
        separated.push_bind_unseparated(&self.film_id);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);

        qb.push(" WHERE ");
        let mut first_pk = true;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM film_category WHERE ");
        
        let mut first_pk = true;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct Film_categoryInsertBuilder {
    pub category_id: Option<u32>,
    pub film_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>,
}

impl Film_categoryInsertBuilder {
    pub fn new() -> Self {
        Self {
            category_id: None,
            film_id: None,
            last_update: None,
        }
    }
    pub fn category_id(mut self, value: u32) -> Self {
        self.category_id = Some(value);
        self
    }
    pub fn film_id(mut self, value: u32) -> Self {
        self.film_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Film_category> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO film_category (");
        
        let mut separated = qb.separated(", ");
        if self.category_id.is_some() {
            separated.push("category_id");
        }
        if self.film_id.is_some() {
            separated.push("film_id");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.category_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.film_id {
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

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Film_category>();
        query.fetch_one(pool).await
    }
}


pub struct Film_categoryFilter {
    pub category_id: Option<u32>,
    pub film_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>
}

impl Film_categoryFilter {

    pub fn new() -> Self {
        Self {
            category_id: None,
            film_id: None,
            last_update: None
        }
    }
    pub fn category_id(mut self, value: u32) -> Self {
        self.category_id = Some(value);
        self
    }
    pub fn film_id(mut self, value: u32) -> Self {
        self.film_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Film_category>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM film_category");
        let mut first = true;
        if self.category_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("category_id = ");
            qb.push_bind(self.category_id.as_ref().unwrap());
        }
        if self.film_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("film_id = ");
            qb.push_bind(self.film_id.as_ref().unwrap());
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

        let query = qb.build_query_as::<Film_category>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM film_category");
        let mut first = true;
        if self.category_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("category_id = ");
            qb.push_bind(self.category_id.as_ref().unwrap());
        }
        if self.film_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("film_id = ");
            qb.push_bind(self.film_id.as_ref().unwrap());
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

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}