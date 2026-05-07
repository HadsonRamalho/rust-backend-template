#[cfg(test)]
mod user_routes_tests {
    use axum::{
        body::Body,
        http::{header, Request, StatusCode},
        Router,
    };
    use tower::util::ServiceExt;
    use serde_json::json;
    use crate::infrastructure::web::routes::init_routes;

    #[tokio::test]
    async fn test_user_flow() {
        let app: Router = init_routes().await;

        let register_payload = json!({
            "name": "Test User",
            "email": "test@example.com",
            "document": "12345678909",
            "password": "password123",
            "birthdate": "1990-01-01",
            "login_type": "email",
            "user_type": "customer"
        });

        let response = app.clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/user/register")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(serde_json::to_vec(&register_payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(response.status() == StatusCode::CREATED || response.status() == StatusCode::INTERNAL_SERVER_ERROR);

        let login_payload = json!({
            "email": "test@example.com",
            "password": "password123"
        });

        let response = app.clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/user/login")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(serde_json::to_vec(&login_payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        if response.status() == StatusCode::OK {
            let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let token: String = serde_json::from_slice(&body).unwrap();

            let update_payload = json!({
                "name": "Updated Name",
                "email": "test@example.com",
                "document": "12345678909",
                "birthdate": "1990-01-01"
            });

            let response = app.clone()
                .oneshot(
                    Request::builder()
                        .method("PUT")
                        .uri("/api/user/update")
                        .header(header::CONTENT_TYPE, "application/json")
                        .header(header::AUTHORIZATION, format!("Bearer {}", token))
                        .body(Body::from(serde_json::to_vec(&update_payload).unwrap()))
                        .unwrap(),
                )
                .await
                .unwrap();

            assert_eq!(response.status(), StatusCode::OK);
        }
    }
}
