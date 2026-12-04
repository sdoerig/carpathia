
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use use chrono::{DateTime, Utc};;

#[derive(Debug, Clone, FromRow)]
pub struct Inventory {
    pub film_id: u32,
    pub inventory_id: u32,
    pub last_update: DateTime<Utc>,
    pub store_id: u32
}

impl Inventory {

    
    pub async fn film(&self, pool: &PgPool)
        -> sqlx::Result<Film>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM film WHERE ");
        
        
        
        qb.push("film_id = ");
        qb.push_bind(self.film_id);

        let query = qb.build_query_as::<Film>();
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
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE inventory SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("film_id = ");
        separated.push_bind_unseparated(&self.film_id);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);
        separated.push("store_id = ");
        separated.push_bind_unseparated(&self.store_id);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("inventory_id = ");
        qb.push_bind(&self.inventory_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM inventory WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("inventory_id = ");
        qb.push_bind(&self.inventory_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct InventoryInsertBuilder {
    pub film_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>,
    pub store_id: Option<u32>,
}

impl InventoryInsertBuilder {
    pub fn new() -> Self {
        Self {
            film_id: None,
            last_update: None,
            store_id: None,
        }
    }
    pub fn film_id(mut self, value: u32) -> Self {
        self.film_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn store_id(mut self, value: u32) -> Self {
        self.store_id = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Inventory> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO inventory (");
        
        let mut separated = qb.separated(", ");
        if self.film_id.is_some() {
            separated.push("film_id");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }
        if self.store_id.is_some() {
            separated.push("store_id");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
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
        if let Some(ref val) = self.store_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Inventory>();
        query.fetch_one(pool).await
    }
}


pub struct InventoryFilter {
    pub film_id: Option<u32>,
    pub inventory_id: Option<u32>,
    pub last_update: Option<DateTime<Utc>>,
    pub store_id: Option<u32>
}

impl InventoryFilter {

    pub fn new() -> Self {
        Self {
            film_id: None,
            inventory_id: None,
            last_update: None,
            store_id: None
        }
    }
    pub fn film_id(mut self, value: u32) -> Self {
        self.film_id = Some(value);
        self
    }
    pub fn inventory_id(mut self, value: u32) -> Self {
        self.inventory_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn store_id(mut self, value: u32) -> Self {
        self.store_id = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Inventory>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM inventory");
        let mut first = true;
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
        if self.inventory_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("inventory_id = ");
            qb.push_bind(self.inventory_id.as_ref().unwrap());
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

        let query = qb.build_query_as::<Inventory>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM inventory");
        let mut first = true;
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
        if self.inventory_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("inventory_id = ");
            qb.push_bind(self.inventory_id.as_ref().unwrap());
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