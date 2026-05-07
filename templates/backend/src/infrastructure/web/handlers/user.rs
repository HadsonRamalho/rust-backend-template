use axum::{Json, extract::State};
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::AsyncPgConnection;
use hyper::{HeaderMap, StatusCode};
use pwhash::bcrypt::verify;
use std::sync::Arc;

use crate::infrastructure::web::dtos::user::{LoginUserDto, RegisterUserDto, UpdateUserDto};
use crate::infrastructure::web::error::ApiError;
use crate::infrastructure::web::middleware::jwt::{extract_claims_from_header, generate_jwt};
use crate::infrastructure::web::jwt::UserAuthInfo;
use crate::application::use_cases::user::register::{RegisterUserUseCase, RegisterUserInput};
use crate::infrastructure::persistence::user::postgres_user_repo::PostgresUserRepository;
use crate::infrastructure::config::database::get_conn;
use crate::domain::entities::user::User;
use crate::infrastructure::persistence::user::model::UserDbModel;
use crate::infrastructure::persistence::schema::users::dsl::*;
use diesel::{ExpressionMethods, QueryDsl};
use diesel_async::RunQueryDsl;

#[utoipa::path(post, path = "/user/register", responses((status = CREATED, body = RegisterUserDto)))]
pub async fn api_register_user(
    State(pool): State<Pool<AsyncPgConnection>>,
    input: Json<RegisterUserDto>,
) -> Result<StatusCode, (StatusCode, Json<String>)> {
    let repo = Arc::new(PostgresUserRepository::new(pool.clone()));
    let use_case = RegisterUserUseCase::new(repo);

    let parsed_birthdate = chrono::NaiveDate::parse_from_str(&input.birthdate, "%Y-%m-%d")
        .map_err(|_| (StatusCode::BAD_REQUEST, Json("Invalid birthdate format".to_string())))?;

    let register_input = RegisterUserInput {
        name: input.name.clone(),
        email: input.email.clone(),
        document: input.document.clone(),
        password: input.password.clone(),
        birthdate: parsed_birthdate,
        login_type: input.login_type.clone(),
        user_type: input.user_type.clone(),
    };

    match use_case.run(register_input).await {
        Ok(_) => Ok(StatusCode::CREATED),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, Json(e))),
    }
}

#[utoipa::path(post, path = "/user/login", responses((status = OK, body = LoginUserDto)))]
pub async fn api_login_user(
    State(pool): State<Pool<AsyncPgConnection>>,
    input: Json<LoginUserDto>,
) -> Result<(StatusCode, Json<String>), (StatusCode, Json<String>)> {
    let mut conn = get_conn(&pool).await?;

    let user_model = users
        .filter(email.eq(&input.email))
        .first::<UserDbModel>(&mut conn)
        .await
        .map_err(|_| (StatusCode::UNAUTHORIZED, Json(ApiError::EmailNotFound.to_string())))?;

    let user = User::from(user_model);

    if !user.is_active() {
        return Err((StatusCode::FORBIDDEN, Json(ApiError::NotActiveUser.to_string())));
    }

    if verify(&input.password, &user.password) {
        let auth_info = UserAuthInfo {
            id: user.id,
            public_id: user.public_id,
            email: user.email.clone(),
            user_type: user.user_type.clone(),
        };
        let token = generate_jwt(auth_info)?;
        return Ok((StatusCode::OK, Json(token)));
    }

    Err((StatusCode::UNAUTHORIZED, Json(ApiError::InvalidPassword.to_string())))
}

pub async fn api_update_user_data(
    State(pool): State<Pool<AsyncPgConnection>>,
    headers: HeaderMap,
    input: Json<UpdateUserDto>,
) -> Result<StatusCode, (StatusCode, Json<String>)> {
    let (_, claims) = extract_claims_from_header(&headers).await?;
    let id_param = claims.id;

    let mut conn = get_conn(&pool).await?;

    diesel::update(users)
        .filter(id.eq(id_param))
        .set((
            name.eq(&input.name),
            email.eq(&input.email),
            document.eq(&input.document),
            birthdate.eq(input.birthdate),
        ))
        .execute(&mut conn)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(e.to_string())))?;

    Ok(StatusCode::OK)
}
