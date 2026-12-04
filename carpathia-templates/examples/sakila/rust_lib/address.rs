
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use use chrono::{DateTime, Utc};;

#[derive(Debug, Clone, FromRow)]
pub struct Address {
    pub address: String,
    pub address2: String,
    pub address_id: u32,
    pub city_id: u32,
    pub district: String,
    pub last_update: DateTime<Utc>,
    pub phone: String,
    pub postal_code: String
}

impl Address {

    
    pub async fn city(&self, pool: &PgPool)
        -> sqlx::Result<City>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM city WHERE ");
        
        
        
        qb.push("city_id = ");
        qb.push_bind(self.city_id);

        let query = qb.build_query_as::<City>();
        query.fetch_one(pool).await
    }

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE address SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("address = ");
        separated.push_bind_unseparated(&self.address);
        separated.push("address2 = ");
        separated.push_bind_unseparated(&self.address2);
        separated.push("city_id = ");
        separated.push_bind_unseparated(&self.city_id);
        separated.push("district = ");
        separated.push_bind_unseparated(&self.district);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);
        separated.push("phone = ");
        separated.push_bind_unseparated(&self.phone);
        separated.push("postal_code = ");
        separated.push_bind_unseparated(&self.postal_code);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("address_id = ");
        qb.push_bind(&self.address_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM address WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("address_id = ");
        qb.push_bind(&self.address_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct AddressInsertBuilder {
    pub address: Option<String>,
    pub address2: Option<String>,
    pub city_id: Option<u32>,
    pub district: Option<String>,
    pub last_update: Option<DateTime<Utc>>,
    pub phone: Option<String>,
    pub postal_code: Option<String>,
}

impl AddressInsertBuilder {
    pub fn new() -> Self {
        Self {
            address: None,
            address2: None,
            city_id: None,
            district: None,
            last_update: None,
            phone: None,
            postal_code: None,
        }
    }
    pub fn address(mut self, value: String) -> Self {
        self.address = Some(value);
        self
    }
    pub fn address2(mut self, value: String) -> Self {
        self.address2 = Some(value);
        self
    }
    pub fn city_id(mut self, value: u32) -> Self {
        self.city_id = Some(value);
        self
    }
    pub fn district(mut self, value: String) -> Self {
        self.district = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn phone(mut self, value: String) -> Self {
        self.phone = Some(value);
        self
    }
    pub fn postal_code(mut self, value: String) -> Self {
        self.postal_code = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Address> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO address (");
        
        let mut separated = qb.separated(", ");
        if self.address.is_some() {
            separated.push("address");
        }
        if self.address2.is_some() {
            separated.push("address2");
        }
        if self.city_id.is_some() {
            separated.push("city_id");
        }
        if self.district.is_some() {
            separated.push("district");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }
        if self.phone.is_some() {
            separated.push("phone");
        }
        if self.postal_code.is_some() {
            separated.push("postal_code");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.address {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.address2 {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.city_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.district {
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
        if let Some(ref val) = self.phone {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.postal_code {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Address>();
        query.fetch_one(pool).await
    }
}


pub struct AddressFilter {
    pub address: Option<String>,
    pub address2: Option<String>,
    pub address_id: Option<u32>,
    pub city_id: Option<u32>,
    pub district: Option<String>,
    pub last_update: Option<DateTime<Utc>>,
    pub phone: Option<String>,
    pub postal_code: Option<String>
}

impl AddressFilter {

    pub fn new() -> Self {
        Self {
            address: None,
            address2: None,
            address_id: None,
            city_id: None,
            district: None,
            last_update: None,
            phone: None,
            postal_code: None
        }
    }
    pub fn address(mut self, value: String) -> Self {
        self.address = Some(value);
        self
    }
    pub fn address2(mut self, value: String) -> Self {
        self.address2 = Some(value);
        self
    }
    pub fn address_id(mut self, value: u32) -> Self {
        self.address_id = Some(value);
        self
    }
    pub fn city_id(mut self, value: u32) -> Self {
        self.city_id = Some(value);
        self
    }
    pub fn district(mut self, value: String) -> Self {
        self.district = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn phone(mut self, value: String) -> Self {
        self.phone = Some(value);
        self
    }
    pub fn postal_code(mut self, value: String) -> Self {
        self.postal_code = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Address>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM address");
        let mut first = true;
        if self.address.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("address = ");
            qb.push_bind(self.address.as_ref().unwrap());
        }
        if self.address2.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("address2 = ");
            qb.push_bind(self.address2.as_ref().unwrap());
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
        if self.city_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("city_id = ");
            qb.push_bind(self.city_id.as_ref().unwrap());
        }
        if self.district.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("district = ");
            qb.push_bind(self.district.as_ref().unwrap());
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
        if self.phone.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("phone = ");
            qb.push_bind(self.phone.as_ref().unwrap());
        }
        if self.postal_code.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("postal_code = ");
            qb.push_bind(self.postal_code.as_ref().unwrap());
        }

        let query = qb.build_query_as::<Address>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM address");
        let mut first = true;
        if self.address.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("address = ");
            qb.push_bind(self.address.as_ref().unwrap());
        }
        if self.address2.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("address2 = ");
            qb.push_bind(self.address2.as_ref().unwrap());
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
        if self.city_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("city_id = ");
            qb.push_bind(self.city_id.as_ref().unwrap());
        }
        if self.district.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("district = ");
            qb.push_bind(self.district.as_ref().unwrap());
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
        if self.phone.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("phone = ");
            qb.push_bind(self.phone.as_ref().unwrap());
        }
        if self.postal_code.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("postal_code = ");
            qb.push_bind(self.postal_code.as_ref().unwrap());
        }

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}