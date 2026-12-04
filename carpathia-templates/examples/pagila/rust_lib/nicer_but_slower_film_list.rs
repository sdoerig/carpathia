

use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};

use sqlx::Type;


#[derive(Debug, Clone, FromRow)]
pub struct Nicer_but_slower_film_list {
    
    pub actors: String,
    
    pub category: String,
    
    pub description: String,
    
    pub fid: i32,
    
    pub length: i16,
    
    pub price: numeric(4,2),
    
    pub rating: MpaaRating,
    
    pub title: String
    
}

impl Nicer_but_slower_film_list {

    
    
        
    
        
    
        
    
        
    
        
    
        
    
        
    
        
    
}

pub struct Nicer_but_slower_film_listFilter {
    
    pub actors: Option<String>,
    
    pub category: Option<String>,
    
    pub description: Option<String>,
    
    pub fid: Option<i32>,
    
    pub length: Option<i16>,
    
    pub price: Option<numeric(4,2)>,
    
    pub rating: Option<MpaaRating>,
    
    pub title: Option<String>
    
}

impl Nicer_but_slower_film_listFilter {

    pub fn new() -> Self {
        Self {
            
            actors: None,
            
            category: None,
            
            description: None,
            
            fid: None,
            
            length: None,
            
            price: None,
            
            rating: None,
            
            title: None
            
        }
    }

    
    pub fn actors(mut self, value: String) -> Self {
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
    
    pub fn fid(mut self, value: i32) -> Self {
        self.fid = Some(value);
        self
    }
    
    pub fn length(mut self, value: i16) -> Self {
        self.length = Some(value);
        self
    }
    
    pub fn price(mut self, value: numeric(4,2)) -> Self {
        self.price = Some(value);
        self
    }
    
    pub fn rating(mut self, value: MpaaRating) -> Self {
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
        
        if self.fid.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("fid = ");
            qb.push_bind(self.fid.as_ref().unwrap());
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
