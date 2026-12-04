
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use use chrono::{DateTime, Utc};;

#[derive(Debug, Clone, FromRow)]
pub struct Country {
    pub country: String,
    pub country_id: u32,
    pub last_update: DateTime<Utc>
}

impl Country {

    

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE country SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("country = ");
        separated.push_bind_unseparated(&self.country);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("country_id = ");
        qb.push_bind(&self.country_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM country WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("country_id = ");
        qb.push_bind(&self.country_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct CountryInsertBuilder {
    pub country: Option<String>,
    pub last_update: Option<DateTime<Utc>>,
}

impl CountryInsertBuilder {
    pub fn new() -> Self {
        Self {
            country: None,
            last_update: None,
        }
    }
    pub fn country(mut self, value: String) -> Self {
        self.country = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Country> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO country (");
        
        let mut separated = qb.separated(", ");
        if self.country.is_some() {
            separated.push("country");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.country {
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

        let query = qb.build_query_as::<Country>();
        query.fetch_one(pool).await
    }
}


pub struct CountryFilter {
    pub country: Option<String>,
    pub country_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>
}

impl CountryFilter {

    pub fn new() -> Self {
        Self {
            country: None,
            country_id: None,
            last_update: None
        }
    }
    pub fn country(mut self, value: String) -> Self {
        self.country = Some(value);
        self
    }
    pub fn country_id(mut self, value: u32) -> Self {
        self.country_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Country>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM country");
        let mut first = true;
        if self.country.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("country = ");
            qb.push_bind(self.country.as_ref().unwrap());
        }
        if self.country_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("country_id = ");
            qb.push_bind(self.country_id.as_ref().unwrap());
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

        let query = qb.build_query_as::<Country>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM country");
        let mut first = true;
        if self.country.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("country = ");
            qb.push_bind(self.country.as_ref().unwrap());
        }
        if self.country_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("country_id = ");
            qb.push_bind(self.country_id.as_ref().unwrap());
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