

use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};


#[derive(Debug, Clone, FromRow)]
pub struct Customer_list {
    
    pub ID: u32,
    
    pub SID: u32,
    
    pub address: String,
    
    pub city: String,
    
    pub country: String,
    
    pub name: varchar(91),
    
    pub notes: varchar(6),
    
    pub phone: String,
    
    pub zip code: String
    
}

impl Customer_list {

    
    
        
    
        
    
        
    
        
    
        
    
        
    
        
    
        
    
        
    
}

pub struct Customer_listFilter {
    
    pub ID: Option<u32>,
    
    pub SID: Option<u32>,
    
    pub address: Option<String>,
    
    pub city: Option<String>,
    
    pub country: Option<String>,
    
    pub name: Option<varchar(91)>,
    
    pub notes: Option<varchar(6)>,
    
    pub phone: Option<String>,
    
    pub zip code: Option<String>
    
}

impl Customer_listFilter {

    pub fn new() -> Self {
        Self {
            
            ID: None,
            
            SID: None,
            
            address: None,
            
            city: None,
            
            country: None,
            
            name: None,
            
            notes: None,
            
            phone: None,
            
            zip code: None
            
        }
    }

    
    pub fn ID(mut self, value: u32) -> Self {
        self.ID = Some(value);
        self
    }
    
    pub fn SID(mut self, value: u32) -> Self {
        self.SID = Some(value);
        self
    }
    
    pub fn address(mut self, value: String) -> Self {
        self.address = Some(value);
        self
    }
    
    pub fn city(mut self, value: String) -> Self {
        self.city = Some(value);
        self
    }
    
    pub fn country(mut self, value: String) -> Self {
        self.country = Some(value);
        self
    }
    
    pub fn name(mut self, value: varchar(91)) -> Self {
        self.name = Some(value);
        self
    }
    
    pub fn notes(mut self, value: varchar(6)) -> Self {
        self.notes = Some(value);
        self
    }
    
    pub fn phone(mut self, value: String) -> Self {
        self.phone = Some(value);
        self
    }
    
    pub fn zip code(mut self, value: String) -> Self {
        self.zip code = Some(value);
        self
    }
    

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Customer_list}>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM customer_list");

        let mut first = true;

        
        if self.ID.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("ID = ");
            qb.push_bind(self.ID.as_ref().unwrap());
        }
        
        if self.SID.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("SID = ");
            qb.push_bind(self.SID.as_ref().unwrap());
        }
        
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
        
        if self.city.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("city = ");
            qb.push_bind(self.city.as_ref().unwrap());
        }
        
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
        
        if self.notes.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("notes = ");
            qb.push_bind(self.notes.as_ref().unwrap());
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
        
        if self.zip code.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("zip code = ");
            qb.push_bind(self.zip code.as_ref().unwrap());
        }
        

        let query = qb.build_query_as::<Customer_list>>();
        query.fetch_all(pool).await
    }
}
