

use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};


#[derive(Debug, Clone, FromRow)]
pub struct Actor_info {
    
    pub actor_id: u32,
    
    pub film_info: mediumtext,
    
    pub first_name: String,
    
    pub last_name: String
    
}

impl Actor_info {

    
    
        
    
        
    
        
    
        
    
}

pub struct Actor_infoFilter {
    
    pub actor_id: Option<u32>,
    
    pub film_info: Option<mediumtext>,
    
    pub first_name: Option<String>,
    
    pub last_name: Option<String>
    
}

impl Actor_infoFilter {

    pub fn new() -> Self {
        Self {
            
            actor_id: None,
            
            film_info: None,
            
            first_name: None,
            
            last_name: None
            
        }
    }

    
    pub fn actor_id(mut self, value: u32) -> Self {
        self.actor_id = Some(value);
        self
    }
    
    pub fn film_info(mut self, value: mediumtext) -> Self {
        self.film_info = Some(value);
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
    

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Actor_info}>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM actor_info");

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
        
        if self.film_info.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("film_info = ");
            qb.push_bind(self.film_info.as_ref().unwrap());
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
        

        let query = qb.build_query_as::<Actor_info>>();
        query.fetch_all(pool).await
    }
}
