use std::env;
use axum::Json;
use dotenvy::dotenv;
use hyper::StatusCode;
use crate::infrastructure::web::error::ApiError;
use diesel_async::{
    AsyncPgConnection,
    pooled_connection::deadpool::{Object, Pool},
};

pub fn get_database_url_from_env() -> Result<String, (StatusCode, Json<String>)> {
    dotenv().ok();
    match env::var("DATABASE_URL") {
        Ok(secret) => Ok(secret),
        Err(error) => Err((
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ApiError::DatabaseConnection(error.to_string()).to_string()),
        )),
    }
}

pub async fn get_conn(
    pool: &Pool<AsyncPgConnection>,
) -> Result<Object<AsyncPgConnection>, (StatusCode, Json<String>)> {
    pool.get()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(e.to_string())))
}
