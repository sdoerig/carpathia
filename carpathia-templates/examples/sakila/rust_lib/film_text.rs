
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};

#[derive(Debug, Clone, FromRow)]
pub struct Film_text {
    pub description: String,
    pub film_id: i32,
    pub title: String
}

impl Film_text {

    

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE film_text SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("description = ");
        separated.push_bind_unseparated(&self.description);
        separated.push("title = ");
        separated.push_bind_unseparated(&self.title);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("film_id = ");
        qb.push_bind(&self.film_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM film_text WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("film_id = ");
        qb.push_bind(&self.film_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct Film_textInsertBuilder {
    pub description: Option<String>,
    pub title: Option<String>,
}

impl Film_textInsertBuilder {
    pub fn new() -> Self {
        Self {
            description: None,
            title: None,
        }
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Film_text> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO film_text (");
        
        let mut separated = qb.separated(", ");
        if self.description.is_some() {
            separated.push("description");
        }
        if self.title.is_some() {
            separated.push("title");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.description {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.title {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Film_text>();
        query.fetch_one(pool).await
    }
}


pub struct Film_textFilter {
    pub description: Option<String>,
    pub film_id: Option<i32>,
    pub title: Option<String>
}

impl Film_textFilter {

    pub fn new() -> Self {
        Self {
            description: None,
            film_id: None,
            title: None
        }
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn film_id(mut self, value: i32) -> Self {
        self.film_id = Some(value);
        self
    }
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Film_text>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM film_text");
        let mut first = true;
        if self.description.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("description = ");
            qb.push_bind(self.description.as_ref().unwrap());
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
        if self.title.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("title = ");
            qb.push_bind(self.title.as_ref().unwrap());
        }

        let query = qb.build_query_as::<Film_text>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM film_text");
        let mut first = true;
        if self.description.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("description = ");
            qb.push_bind(self.description.as_ref().unwrap());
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
        if self.title.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("title = ");
            qb.push_bind(self.title.as_ref().unwrap());
        }

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}