use crate::application::repositories::user::UserRepository;
use crate::domain::entities::user::User;
use crate::infrastructure::persistence::user::model::UserDbModel;
use crate::infrastructure::persistence::schema::users::dsl::*;
use async_trait::async_trait;
use diesel::prelude::*;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

pub struct PostgresUserRepository {
    pool: Pool<AsyncPgConnection>,
}

impl PostgresUserRepository {
    pub fn new(pool: Pool<AsyncPgConnection>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn save(&self, user: &User) -> Result<(), String> {
        let mut conn = self.pool.get().await.map_err(|e| e.to_string())?;

        let db_model = UserDbModel::from(user);

        diesel::insert_into(users)
            .values(&db_model)
            .execute(&mut conn)
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    async fn find_by_email(&self, user_email: &str) -> Result<Option<User>, String> {
        let mut conn = self.pool.get().await.map_err(|e| e.to_string())?;

        let result = users
            .filter(email.eq(user_email))
            .first::<UserDbModel>(&mut conn)
            .await
            .optional()
            .map_err(|e| e.to_string())?;

        Ok(result.map(User::from))
    }

    async fn find_by_id(&self, user_id: &Uuid) -> Result<Option<User>, String> {
        let mut conn = self.pool.get().await.map_err(|e| e.to_string())?;

        let result = users
            .filter(id.eq(user_id))
            .first::<UserDbModel>(&mut conn)
            .await
            .optional()
            .map_err(|e| e.to_string())?;

        Ok(result.map(User::from))
    }
}
