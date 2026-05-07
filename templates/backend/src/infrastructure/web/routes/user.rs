use crate::infrastructure::web::handlers::user::{api_login_user, api_register_user, api_update_user_data};
use axum::{routing::post, routing::put};
use diesel_async::{AsyncPgConnection, pooled_connection::deadpool::Pool};
use utoipa_axum::router::OpenApiRouter;

pub async fn user_routes() -> OpenApiRouter<Pool<AsyncPgConnection>> {
    OpenApiRouter::new()
        .route("/register", post(api_register_user))
        .route("/login", post(api_login_user))
        .route("/update", put(api_update_user_data))
}
