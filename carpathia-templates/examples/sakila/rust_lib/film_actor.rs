
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow)]
pub struct Film_actor {
    pub actor_id: u32,
    pub film_id: u32,
    pub last_update: DateTime<Utc>
}

impl Film_actor {

    
    pub async fn actor(&self, pool: &PgPool)
        -> sqlx::Result<Actor>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM actor WHERE ");
        
        
        
        qb.push("actor_id = ");
        qb.push_bind(self.actor_id);

        let query = qb.build_query_as::<Actor>();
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
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE film_actor SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("actor_id = ");
        separated.push_bind_unseparated(&self.actor_id);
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
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM film_actor WHERE ");
        
        let mut first_pk = true;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct Film_actorInsertBuilder {
    pub actor_id: Option<u32>,
    pub film_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>,
}

impl Film_actorInsertBuilder {
    pub fn new() -> Self {
        Self {
            actor_id: None,
            film_id: None,
            last_update: None,
        }
    }
    pub fn actor_id(mut self, value: u32) -> Self {
        self.actor_id = Some(value);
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

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Film_actor> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO film_actor (");
        
        let mut separated = qb.separated(", ");
        if self.actor_id.is_some() {
            separated.push("actor_id");
        }
        if self.film_id.is_some() {
            separated.push("film_id");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.actor_id {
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

        let query = qb.build_query_as::<Film_actor>();
        query.fetch_one(pool).await
    }
}


pub struct Film_actorFilter {
    pub actor_id: Option<u32>,
    pub film_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>
}

impl Film_actorFilter {

    pub fn new() -> Self {
        Self {
            actor_id: None,
            film_id: None,
            last_update: None
        }
    }
    pub fn actor_id(mut self, value: u32) -> Self {
        self.actor_id = Some(value);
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
        -> sqlx::Result<Vec<Film_actor>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM film_actor");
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

        let query = qb.build_query_as::<Film_actor>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM film_actor");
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