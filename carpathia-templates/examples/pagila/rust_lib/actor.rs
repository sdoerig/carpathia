
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow)]
pub struct Marianne {
    pub actor_id: i32,
    pub first_name: String,
    pub last_name: String,
    pub last_update: DateTime<Utc>
}

impl Marianne {

    

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE actor SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("first_name = ");
        separated.push_bind_unseparated(&self.first_name);
        separated.push("last_name = ");
        separated.push_bind_unseparated(&self.last_name);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("actor_id = ");
        qb.push_bind(&self.actor_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM actor WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("actor_id = ");
        qb.push_bind(&self.actor_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct MarianneInsertBuilder {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub last_update: Option<DateTime<Utc>>,
}

impl MarianneInsertBuilder {
    pub fn new() -> Self {
        Self {
            first_name: None,
            last_name: None,
            last_update: None,
        }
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

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Marianne> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO actor (");
        
        let mut separated = qb.separated(", ");
        if self.first_name.is_some() {
            separated.push("first_name");
        }
        if self.last_name.is_some() {
            separated.push("last_name");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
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

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Marianne>();
        query.fetch_one(pool).await
    }
}


pub struct MarianneFilter {
    pub actor_id: Option<i32>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub last_update: Option<DateTime<Utc>>
}

impl MarianneFilter {

    pub fn new() -> Self {
        Self {
            actor_id: None,
            first_name: None,
            last_name: None,
            last_update: None
        }
    }
    pub fn actor_id(mut self, value: i32) -> Self {
        self.actor_id = Some(value);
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

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Marianne>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM actor");
        let mut first = true;
        if self.actor_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("actor_id = ");
            qb.push_bind(self.actor_id.as_ref().unwrap());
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

        let query = qb.build_query_as::<Marianne>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM actor");
        let mut first = true;
        if self.actor_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("actor_id = ");
            qb.push_bind(self.actor_id.as_ref().unwrap());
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

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}