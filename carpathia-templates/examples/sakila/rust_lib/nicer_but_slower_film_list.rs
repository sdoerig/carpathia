

use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};

use use rust_decimal::Decimal;;

use use serde::{Deserialize, Serialize}; use strum::EnumString;;


#[derive(Debug, Clone, FromRow)]
pub struct Nicer_but_slower_film_list {
    
    pub FID: u32,
    
    pub actors: mediumtext,
    
    pub category: String,
    
    pub description: String,
    
    pub length: u16,
    
    pub price: Decimal,
    
    pub rating: Rating (eigener Enum, derive Serialize, Deserialize, EnumString, sqlx::Type; varianten: G, Pg -> "PG", Pg13 -> "PG-13", R, Nc17 -> "NC-17"),
    
    pub title: String
    
}

impl Nicer_but_slower_film_list {

    
    
        
    
        
    
        
    
        
    
        
    
        
    
        
    
        
    
}

pub struct Nicer_but_slower_film_listFilter {
    
    pub FID: Option<u32>,
    
    pub actors: Option<mediumtext>,
    
    pub category: Option<String>,
    
    pub description: Option<String>,
    
    pub length: Option<u16>,
    
    pub price: Option<Decimal>,
    
    pub rating: Option<Rating (eigener Enum, derive Serialize, Deserialize, EnumString, sqlx::Type; varianten: G, Pg -> "PG", Pg13 -> "PG-13", R, Nc17 -> "NC-17")>,
    
    pub title: Option<String>
    
}

impl Nicer_but_slower_film_listFilter {

    pub fn new() -> Self {
        Self {
            
            FID: None,
            
            actors: None,
            
            category: None,
            
            description: None,
            
            length: None,
            
            price: None,
            
            rating: None,
            
            title: None
            
        }
    }

    
    pub fn FID(mut self, value: u32) -> Self {
        self.FID = Some(value);
        self
    }
    
    pub fn actors(mut self, value: mediumtext) -> Self {
        self.actors = Some(value);
        self
    }
    
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    
    pub fn length(mut self, value: u16) -> Self {
        self.length = Some(value);
        self
    }
    
    pub fn price(mut self, value: Decimal) -> Self {
        self.price = Some(value);
        self
    }
    
    pub fn rating(mut self, value: Rating (eigener Enum, derive Serialize, Deserialize, EnumString, sqlx::Type; varianten: G, Pg -> "PG", Pg13 -> "PG-13", R, Nc17 -> "NC-17")) -> Self {
        self.rating = Some(value);
        self
    }
    
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }
    

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Nicer_but_slower_film_list}>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM nicer_but_slower_film_list");

        let mut first = true;

        
        if self.FID.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("FID = ");
            qb.push_bind(self.FID.as_ref().unwrap());
        }
        
        if self.actors.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("actors = ");
            qb.push_bind(self.actors.as_ref().unwrap());
        }
        
        if self.category.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("category = ");
            qb.push_bind(self.category.as_ref().unwrap());
        }
        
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
        
        if self.length.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("length = ");
            qb.push_bind(self.length.as_ref().unwrap());
        }
        
        if self.price.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("price = ");
            qb.push_bind(self.price.as_ref().unwrap());
        }
        
        if self.rating.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("rating = ");
            qb.push_bind(self.rating.as_ref().unwrap());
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
        

        let query = qb.build_query_as::<Nicer_but_slower_film_list>>();
        query.fetch_all(pool).await
    }
}
