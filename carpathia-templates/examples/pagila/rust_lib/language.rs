
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow)]
pub struct Language {
    pub language_id: i32,
    pub last_update: DateTime<Utc>,
    pub name: character(20)
}

impl Language {

    

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE language SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);
        separated.push("name = ");
        separated.push_bind_unseparated(&self.name);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("language_id = ");
        qb.push_bind(&self.language_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM language WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("language_id = ");
        qb.push_bind(&self.language_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct LanguageInsertBuilder {
    pub last_update: Option<DateTime<Utc>>,
    pub name: Option<character(20)>,
}

impl LanguageInsertBuilder {
    pub fn new() -> Self {
        Self {
            last_update: None,
            name: None,
        }
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn name(mut self, value: character(20)) -> Self {
        self.name = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Language> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO language (");
        
        let mut separated = qb.separated(", ");
        if self.last_update.is_some() {
            separated.push("last_update");
        }
        if self.name.is_some() {
            separated.push("name");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.last_update {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.name {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Language>();
        query.fetch_one(pool).await
    }
}


pub struct LanguageFilter {
    pub language_id: Option<i32>,
    pub last_update: Option<DateTime<Utc>>,
    pub name: Option<character(20)>
}

impl LanguageFilter {

    pub fn new() -> Self {
        Self {
            language_id: None,
            last_update: None,
            name: None
        }
    }
    pub fn language_id(mut self, value: i32) -> Self {
        self.language_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn name(mut self, value: character(20)) -> Self {
        self.name = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Language>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM language");
        let mut first = true;
        if self.language_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("language_id = ");
            qb.push_bind(self.language_id.as_ref().unwrap());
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
        if self.name.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("name = ");
            qb.push_bind(self.name.as_ref().unwrap());
        }

        let query = qb.build_query_as::<Language>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM language");
        let mut first = true;
        if self.language_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("language_id = ");
            qb.push_bind(self.language_id.as_ref().unwrap());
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
        if self.name.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("name = ");
            qb.push_bind(self.name.as_ref().unwrap());
        }

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}