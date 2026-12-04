
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};

#[derive(Debug, Clone, FromRow)]
pub struct Personen {
    pub biografie: String,
    pub id: i32,
    pub name: String
}

impl Personen {

    

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE personen SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("biografie = ");
        separated.push_bind_unseparated(&self.biografie);
        separated.push("name = ");
        separated.push_bind_unseparated(&self.name);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("id = ");
        qb.push_bind(&self.id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM personen WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("id = ");
        qb.push_bind(&self.id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct PersonenInsertBuilder {
    pub biografie: Option<String>,
    pub name: Option<String>,
}

impl PersonenInsertBuilder {
    pub fn new() -> Self {
        Self {
            biografie: None,
            name: None,
        }
    }
    pub fn biografie(mut self, value: String) -> Self {
        self.biografie = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Personen> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO personen (");
        
        let mut separated = qb.separated(", ");
        if self.biografie.is_some() {
            separated.push("biografie");
        }
        if self.name.is_some() {
            separated.push("name");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.biografie {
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

        let query = qb.build_query_as::<Personen>();
        query.fetch_one(pool).await
    }
}


pub struct PersonenFilter {
    pub biografie: Option<String>,
    pub id: Option<i32>,
    pub name: Option<String>
}

impl PersonenFilter {

    pub fn new() -> Self {
        Self {
            biografie: None,
            id: None,
            name: None
        }
    }
    pub fn biografie(mut self, value: String) -> Self {
        self.biografie = Some(value);
        self
    }
    pub fn id(mut self, value: i32) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Personen>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM personen");
        let mut first = true;
        if self.biografie.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("biografie = ");
            qb.push_bind(self.biografie.as_ref().unwrap());
        }
        if self.id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("id = ");
            qb.push_bind(self.id.as_ref().unwrap());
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

        let query = qb.build_query_as::<Personen>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM personen");
        let mut first = true;
        if self.biografie.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("biografie = ");
            qb.push_bind(self.biografie.as_ref().unwrap());
        }
        if self.id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("id = ");
            qb.push_bind(self.id.as_ref().unwrap());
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