
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use chrono::{DateTime, Utc};
use sqlx::Type;

#[derive(Debug, Clone, FromRow)]
pub struct Film {
    pub description: String,
    pub film_id: i32,
    pub fulltext: String,
    pub language_id: i32,
    pub last_update: DateTime<Utc>,
    pub length: i16,
    pub original_language_id: i32,
    pub rating: MpaaRating,
    pub release_year: year,
    pub rental_duration: i16,
    pub rental_rate: numeric(4,2),
    pub replacement_cost: numeric(5,2),
    pub special_features: Vec<Vec<String>>,
    pub title: String
}

impl Film {

    
    pub async fn language(&self, pool: &PgPool)
        -> sqlx::Result<Language>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM language WHERE ");
        
        
        
        qb.push("language_id = ");
        qb.push_bind(self.language_id);

        let query = qb.build_query_as::<Language>();
        query.fetch_one(pool).await
    }
    pub async fn language(&self, pool: &PgPool)
        -> sqlx::Result<Language>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM language WHERE ");
        
        
        
        qb.push("language_id = ");
        qb.push_bind(self.original_language_id);

        let query = qb.build_query_as::<Language>();
        query.fetch_one(pool).await
    }

    
    pub async fn update(&self, pool: &PgPool) -> sqlx::Result<Self> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE film SET ");
        
        let mut separated = qb.separated(", ");
        separated.push("description = ");
        separated.push_bind_unseparated(&self.description);
        separated.push("fulltext = ");
        separated.push_bind_unseparated(&self.fulltext);
        separated.push("language_id = ");
        separated.push_bind_unseparated(&self.language_id);
        separated.push("last_update = ");
        separated.push_bind_unseparated(&self.last_update);
        separated.push("length = ");
        separated.push_bind_unseparated(&self.length);
        separated.push("original_language_id = ");
        separated.push_bind_unseparated(&self.original_language_id);
        separated.push("rating = ");
        separated.push_bind_unseparated(&self.rating);
        separated.push("release_year = ");
        separated.push_bind_unseparated(&self.release_year);
        separated.push("rental_duration = ");
        separated.push_bind_unseparated(&self.rental_duration);
        separated.push("rental_rate = ");
        separated.push_bind_unseparated(&self.rental_rate);
        separated.push("replacement_cost = ");
        separated.push_bind_unseparated(&self.replacement_cost);
        separated.push("special_features = ");
        separated.push_bind_unseparated(&self.special_features);
        separated.push("title = ");
        separated.push_bind_unseparated(&self.title);

        qb.push(" WHERE ");
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("film_id = ");
        qb.push_bind(&self.film_id);
        first_pk = false;

        qb.push(" RETURNING *");

        let query = qb.build_query_as::<Self>();
        query.fetch_one(pool).await
    }

    
    pub async fn delete(self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM film WHERE ");
        
        let mut first_pk = true;
        if !first_pk {
            qb.push(" AND ");
        }
        qb.push("film_id = ");
        qb.push_bind(&self.film_id);
        first_pk = false;

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}


pub struct FilmInsertBuilder {
    pub description: Option<String>,
    pub fulltext: Option<String>,
    pub language_id: Option<i32>,
    pub last_update: Option<DateTime<Utc>>,
    pub length: Option<i16>,
    pub original_language_id: Option<i32>,
    pub rating: Option<MpaaRating>,
    pub release_year: Option<year>,
    pub rental_duration: Option<i16>,
    pub rental_rate: Option<numeric(4,2)>,
    pub replacement_cost: Option<numeric(5,2)>,
    pub special_features: Option<Vec<Vec<String>>>,
    pub title: Option<String>,
}

impl FilmInsertBuilder {
    pub fn new() -> Self {
        Self {
            description: None,
            fulltext: None,
            language_id: None,
            last_update: None,
            length: None,
            original_language_id: None,
            rating: None,
            release_year: None,
            rental_duration: None,
            rental_rate: None,
            replacement_cost: None,
            special_features: None,
            title: None,
        }
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn fulltext(mut self, value: String) -> Self {
        self.fulltext = Some(value);
        self
    }
    pub fn language_id(mut self, value: i32) -> Self {
        self.language_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn length(mut self, value: i16) -> Self {
        self.length = Some(value);
        self
    }
    pub fn original_language_id(mut self, value: i32) -> Self {
        self.original_language_id = Some(value);
        self
    }
    pub fn rating(mut self, value: MpaaRating) -> Self {
        self.rating = Some(value);
        self
    }
    pub fn release_year(mut self, value: year) -> Self {
        self.release_year = Some(value);
        self
    }
    pub fn rental_duration(mut self, value: i16) -> Self {
        self.rental_duration = Some(value);
        self
    }
    pub fn rental_rate(mut self, value: numeric(4,2)) -> Self {
        self.rental_rate = Some(value);
        self
    }
    pub fn replacement_cost(mut self, value: numeric(5,2)) -> Self {
        self.replacement_cost = Some(value);
        self
    }
    pub fn special_features(mut self, value: Vec<Vec<String>>) -> Self {
        self.special_features = Some(value);
        self
    }
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }

    pub async fn insert(self, pool: &PgPool) -> sqlx::Result<Film> {
        let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO film (");
        
        let mut separated = qb.separated(", ");
        if self.description.is_some() {
            separated.push("description");
        }
        if self.fulltext.is_some() {
            separated.push("fulltext");
        }
        if self.language_id.is_some() {
            separated.push("language_id");
        }
        if self.last_update.is_some() {
            separated.push("last_update");
        }
        if self.length.is_some() {
            separated.push("length");
        }
        if self.original_language_id.is_some() {
            separated.push("original_language_id");
        }
        if self.rating.is_some() {
            separated.push("rating");
        }
        if self.release_year.is_some() {
            separated.push("release_year");
        }
        if self.rental_duration.is_some() {
            separated.push("rental_duration");
        }
        if self.rental_rate.is_some() {
            separated.push("rental_rate");
        }
        if self.replacement_cost.is_some() {
            separated.push("replacement_cost");
        }
        if self.special_features.is_some() {
            separated.push("special_features");
        }
        if self.title.is_some() {
            separated.push("title");
        }

        separated.push_unseparated(") VALUES (");

        let mut first = true;
        if let Some(ref val) = self.description {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.fulltext {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.language_id {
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
        if let Some(ref val) = self.length {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.original_language_id {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.rating {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.release_year {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.rental_duration {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.rental_rate {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.replacement_cost {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.special_features {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }
        if let Some(ref val) = self.title {
            if !first {
                qb.push(", ");
            }
            qb.push_bind(val);
            first = false;
        }

        qb.push(") RETURNING *");

        let query = qb.build_query_as::<Film>();
        query.fetch_one(pool).await
    }
}


pub struct FilmFilter {
    pub description: Option<String>,
    pub film_id: Option<i32>,
    pub fulltext: Option<String>,
    pub language_id: Option<i32>,
    pub last_update: Option<DateTime<Utc>>,
    pub length: Option<i16>,
    pub original_language_id: Option<i32>,
    pub rating: Option<MpaaRating>,
    pub release_year: Option<year>,
    pub rental_duration: Option<i16>,
    pub rental_rate: Option<numeric(4,2)>,
    pub replacement_cost: Option<numeric(5,2)>,
    pub special_features: Option<Vec<Vec<String>>>,
    pub title: Option<String>
}

impl FilmFilter {

    pub fn new() -> Self {
        Self {
            description: None,
            film_id: None,
            fulltext: None,
            language_id: None,
            last_update: None,
            length: None,
            original_language_id: None,
            rating: None,
            release_year: None,
            rental_duration: None,
            rental_rate: None,
            replacement_cost: None,
            special_features: None,
            title: None
        }
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn film_id(mut self, value: i32) -> Self {
        self.film_id = Some(value);
        self
    }
    pub fn fulltext(mut self, value: String) -> Self {
        self.fulltext = Some(value);
        self
    }
    pub fn language_id(mut self, value: i32) -> Self {
        self.language_id = Some(value);
        self
    }
    pub fn last_update(mut self, value: DateTime<Utc>) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn length(mut self, value: i16) -> Self {
        self.length = Some(value);
        self
    }
    pub fn original_language_id(mut self, value: i32) -> Self {
        self.original_language_id = Some(value);
        self
    }
    pub fn rating(mut self, value: MpaaRating) -> Self {
        self.rating = Some(value);
        self
    }
    pub fn release_year(mut self, value: year) -> Self {
        self.release_year = Some(value);
        self
    }
    pub fn rental_duration(mut self, value: i16) -> Self {
        self.rental_duration = Some(value);
        self
    }
    pub fn rental_rate(mut self, value: numeric(4,2)) -> Self {
        self.rental_rate = Some(value);
        self
    }
    pub fn replacement_cost(mut self, value: numeric(5,2)) -> Self {
        self.replacement_cost = Some(value);
        self
    }
    pub fn special_features(mut self, value: Vec<Vec<String>>) -> Self {
        self.special_features = Some(value);
        self
    }
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }

    pub async fn fetch_all(&self, pool: &PgPool)
        -> sqlx::Result<Vec<Film>>
    {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT * FROM film");
        let mut first = true;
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
        if self.fulltext.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("fulltext = ");
            qb.push_bind(self.fulltext.as_ref().unwrap());
        }
        if self.language_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("language_id = ");
            qb.push_bind(self.language_id.as_ref().unwrap());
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
        if self.original_language_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("original_language_id = ");
            qb.push_bind(self.original_language_id.as_ref().unwrap());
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
        if self.release_year.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("release_year = ");
            qb.push_bind(self.release_year.as_ref().unwrap());
        }
        if self.rental_duration.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("rental_duration = ");
            qb.push_bind(self.rental_duration.as_ref().unwrap());
        }
        if self.rental_rate.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("rental_rate = ");
            qb.push_bind(self.rental_rate.as_ref().unwrap());
        }
        if self.replacement_cost.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("replacement_cost = ");
            qb.push_bind(self.replacement_cost.as_ref().unwrap());
        }
        if self.special_features.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("special_features = ");
            qb.push_bind(self.special_features.as_ref().unwrap());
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

        let query = qb.build_query_as::<Film>();
        query.fetch_all(pool).await
    }

    pub async fn delete_by_filter(&self, pool: &PgPool) -> sqlx::Result<u64> {
        let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM film");
        let mut first = true;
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
        if self.fulltext.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("fulltext = ");
            qb.push_bind(self.fulltext.as_ref().unwrap());
        }
        if self.language_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("language_id = ");
            qb.push_bind(self.language_id.as_ref().unwrap());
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
        if self.original_language_id.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("original_language_id = ");
            qb.push_bind(self.original_language_id.as_ref().unwrap());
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
        if self.release_year.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("release_year = ");
            qb.push_bind(self.release_year.as_ref().unwrap());
        }
        if self.rental_duration.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("rental_duration = ");
            qb.push_bind(self.rental_duration.as_ref().unwrap());
        }
        if self.rental_rate.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("rental_rate = ");
            qb.push_bind(self.rental_rate.as_ref().unwrap());
        }
        if self.replacement_cost.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("replacement_cost = ");
            qb.push_bind(self.replacement_cost.as_ref().unwrap());
        }
        if self.special_features.is_some() {
            if first {
                qb.push(" WHERE ");
                first = false;
            } else {
                qb.push(" AND ");
            }
            qb.push("special_features = ");
            qb.push_bind(self.special_features.as_ref().unwrap());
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

        let result = qb.build().execute(pool).await?;
        Ok(result.rows_affected())
    }
}