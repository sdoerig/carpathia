

use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};

use rust_decimal::Decimal;


#[derive(Debug, Clone, FromRow)]
pub struct Rental_by_category {
    
    pub category: String,
    
    pub total_sales: Decimal
    
}

impl Rental_by_category {

    
    
        
    
        
    
}

pub struct Rental_by_categoryFilter {
    
    pub category: Option<String>,
    
    pub total_sales: Option<Decimal>
    
}

impl Rental_by_categoryFilter {

    pub fn new() -> Self {
        Self {
            
            category: None,
            
            total_sales: None
            
        }
    }

    
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    
    pub fn total_sales(mut self, value: Decimal) -> Self {
        self.total_sales = Some(value);
        self
    }
    

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Rental_by_category}>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM rental_by_category");

        let mut first = true;

        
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
        
        if self.total_sales.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("total_sales = ");
            qb.push_bind(self.total_sales.as_ref().unwrap());
        }
        

        let query = qb.build_query_as::<Rental_by_category>>();
        query.fetch_all(pool).await
    }
}
