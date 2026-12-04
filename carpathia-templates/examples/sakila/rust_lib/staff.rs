
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use use chrono::{DateTime, Utc};;

#[derive(Debug, Clone, FromRow)]
pub struct Staff {
    pub active: bool,
    pub address_id: u32,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub last_update: DateTime<Utc>,
    pub password: String,
    pub picture: Vec<u8>,
    pub staff_id: u32,
    pub store_id: u32,
    pub username: String
}

impl Staff {

    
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
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE staff SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("active = ");
        separated.push_bind_unseparated(&self.active);
        separated.push("address_id = ");
        separated.push_bind_unseparated(&self.address_id);
        separated.push("email = ");
        separated.push_bind_unseparated(&self.email);
        separated.push("first_name = ");
        separated.push_bind_unseparated(&self.first_name);
        separated.push("last_name = ");
        separated.push_bind_unseparated(&self.last_name);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);
        separated.push("password = ");
        separated.push_bind_unseparated(&self.password);
        separated.push("picture = ");
        separated.push_bind_unseparated(&self.picture);
        separated.push("store_id = ");
        separated.push_bind_unseparated(&self.store_id);
        separated.push("username = ");
        separated.push_bind_unseparated(&self.username);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("staff_id = ");
        qb.push_bind(&self.staff_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM staff WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("staff_id = ");
        qb.push_bind(&self.staff_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct StaffInsertBuilder {
    pub active: Option<bool>,
    pub address_id: Option<u32>,
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub last_update: Option<DateTime<Utc>>,
    pub password: Option<String>,
    pub picture: Option<Vec<u8>>,
    pub store_id: Option<u32>,
    pub username: Option<String>,
}

impl StaffInsertBuilder {
    pub fn new() -> Self {
        Self {
            active: None,
            address_id: None,
            email: None,
            first_name: None,
            last_name: None,
            last_update: None,
            password: None,
            picture: None,
            store_id: None,
            username: None,
        }
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn address_id(mut self, value: u32) -> Self {
        self.address_id = Some(value);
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
    pub fn password(mut self, value: String) -> Self {
        self.password = Some(value);
        self
    }
    pub fn picture(mut self, value: Vec<u8>) -> Self {
        self.picture = Some(value);
        self
    }
    pub fn store_id(mut self, value: u32) -> Self {
        self.store_id = Some(value);
        self
    }
    pub fn username(mut self, value: String) -> Self {
        self.username = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Staff> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO staff (");
        
        let mut separated = qb.separated(", ");
        if self.active.is_some() {
            separated.push("active");
        }
        if self.address_id.is_some() {
            separated.push("address_id");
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
        if self.password.is_some() {
            separated.push("password");
        }
        if self.picture.is_some() {
            separated.push("picture");
        }
        if self.store_id.is_some() {
            separated.push("store_id");
        }
        if self.username.is_some() {
            separated.push("username");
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
        if let Some(ref val) = self.address_id {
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
        if let Some(ref val) = self.password {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.picture {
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
        if let Some(ref val) = self.username {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Staff>();
        query.fetch_one(pool).await
    }
}


pub struct StaffFilter {
    pub active: Option<bool>,
    pub address_id: Option<u32>,
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub last_update: Option<DateTime<Utc>>,
    pub password: Option<String>,
    pub picture: Option<Vec<u8>>,
    pub staff_id: Option<u32>,
    pub store_id: Option<u32>,
    pub username: Option<String>
}

impl StaffFilter {

    pub fn new() -> Self {
        Self {
            active: None,
            address_id: None,
            email: None,
            first_name: None,
            last_name: None,
            last_update: None,
            password: None,
            picture: None,
            staff_id: None,
            store_id: None,
            username: None
        }
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn address_id(mut self, value: u32) -> Self {
        self.address_id = Some(value);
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
    pub fn password(mut self, value: String) -> Self {
        self.password = Some(value);
        self
    }
    pub fn picture(mut self, value: Vec<u8>) -> Self {
        self.picture = Some(value);
        self
    }
    pub fn staff_id(mut self, value: u32) -> Self {
        self.staff_id = Some(value);
        self
    }
    pub fn store_id(mut self, value: u32) -> Self {
        self.store_id = Some(value);
        self
    }
    pub fn username(mut self, value: String) -> Self {
        self.username = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Staff>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM staff");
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
        if self.password.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("password = ");
            qb.push_bind(self.password.as_ref().unwrap());
        }
        if self.picture.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("picture = ");
            qb.push_bind(self.picture.as_ref().unwrap());
        }
        if self.staff_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("staff_id = ");
            qb.push_bind(self.staff_id.as_ref().unwrap());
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
        if self.username.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("username = ");
            qb.push_bind(self.username.as_ref().unwrap());
        }

        let query = qb.build_query_as::<Staff>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM staff");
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
        if self.password.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("password = ");
            qb.push_bind(self.password.as_ref().unwrap());
        }
        if self.picture.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("picture = ");
            qb.push_bind(self.picture.as_ref().unwrap());
        }
        if self.staff_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("staff_id = ");
            qb.push_bind(self.staff_id.as_ref().unwrap());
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
        if self.username.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("username = ");
            qb.push_bind(self.username.as_ref().unwrap());
        }

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}