

use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};

use rust_decimal::Decimal;


#[derive(Debug, Clone, FromRow)]
pub struct Sales_by_store {
    
    pub manager: String,
    
    pub store: String,
    
    pub total_sales: Decimal
    
}

impl Sales_by_store {

    
    
        
    
        
    
        
    
}

pub struct Sales_by_storeFilter {
    
    pub manager: Option<String>,
    
    pub store: Option<String>,
    
    pub total_sales: Option<Decimal>
    
}

impl Sales_by_storeFilter {

    pub fn new() -> Self {
        Self {
            
            manager: None,
            
            store: None,
            
            total_sales: None
            
        }
    }

    
    pub fn manager(mut self, value: String) -> Self {
        self.manager = Some(value);
        self
    }
    
    pub fn store(mut self, value: String) -> Self {
        self.store = Some(value);
        self
    }
    
    pub fn total_sales(mut self, value: Decimal) -> Self {
        self.total_sales = Some(value);
        self
    }
    

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Sales_by_store}>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM sales_by_store");

        let mut first = true;

        
        if self.manager.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("manager = ");
            qb.push_bind(self.manager.as_ref().unwrap());
        }
        
        if self.store.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("store = ");
            qb.push_bind(self.store.as_ref().unwrap());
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
        

        let query = qb.build_query_as::<Sales_by_store>>();
        query.fetch_all(pool).await
    }
}
