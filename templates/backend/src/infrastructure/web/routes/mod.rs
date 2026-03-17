use axum::{Router, Json};
use hyper::StatusCode;
use crate::infrastructure::web::error::ApiError;

pub mod docs;
pub mod user;

// @marker:db-imports
use crate::infrastructure::config::database::get_database_url_from_env;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::AsyncPgConnection;
// @end:db-imports

// @marker:auth-imports
use crate::infrastructure::web::middleware::jwt::jwt_auth;
use axum::middleware;
// @end:auth-imports

// @marker:user-imports
use crate::infrastructure::web::routes::user::user_routes;
// @end:user-imports

// @marker:docs-imports
use crate::infrastructure::web::routes::docs::get_api_docs;
use utoipa_swagger_ui::SwaggerUi;
// @end:docs-imports

pub async fn print_protected_route() -> Result<(StatusCode, Json<String>), (StatusCode, Json<ApiError>)> {
    Ok((StatusCode::OK, Json("Protected route!".to_string())))
}

pub async fn init_routes() -> Router {
    // @marker:db-init
    let db_url = get_database_url_from_env().ok();
    if let Some(db_url) = db_url {
        let mut config = diesel_async::pooled_connection::ManagerConfig::default();
        config.custom_setup = Box::new(establish_connection);
        let mgr = diesel_async::pooled_connection::AsyncDieselConnectionManager::<AsyncPgConnection>::new_with_config(db_url, config);
        let pool = Pool::builder(mgr).max_size(10).build().unwrap();
        
        let mut router = Router::new();
        
        // @marker:user-routes
        router = router.nest("/api/user", user_routes().await.into());
        // @end:user-routes

        // @marker:protected-routes
        router = router.nest("/api", Router::new()
            .route("/protected", axum::routing::get(print_protected_route))
            .layer(middleware::from_fn(jwt_auth))
            .with_state(pool.clone()));
        // @end:protected-routes

        // @marker:docs-routes
        router = router.merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", get_api_docs()));
        // @end:docs-routes

        return router.with_state(pool);
    }
    // @end:db-init
    Router::new()
}

// @marker:db-connection
pub fn establish_connection(config: &str) -> futures_util::future::BoxFuture<diesel::ConnectionResult<AsyncPgConnection>> {
    use futures_util::FutureExt;
    use rustls_platform_verifier::ConfigVerifierExt;
    let fut = async {
        let rustls_config = rustls::ClientConfig::with_platform_verifier().unwrap();
        let tls = tokio_postgres_rustls::MakeRustlsConnect::new(rustls_config);
        let (client, conn) = tokio_postgres::connect(config, tls)
            .await
            .map_err(|e| diesel::ConnectionError::BadConnection(e.to_string()))?;
        AsyncPgConnection::try_from_client_and_connection(client, conn).await
    };
    fut.boxed()
}
// @end:db-connection
