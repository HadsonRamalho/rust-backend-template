use axum::{Json, extract::State};
use hyper::StatusCode;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::sync::Arc;
use utoipa::ToSchema;
use validator::ValidateEmail;

use crate::application::use_cases::user::register::{RegisterUserInput, RegisterUserUseCase};

#[derive(Serialize, Deserialize, ToSchema)]
pub struct RegisterUserDto {
    pub name: String,
    pub email: String,
    pub document: String,
    pub password: String,
    pub birthdate: String,
    pub login_type: String,
    pub user_type: String,
}

impl RegisterUserDto {
    pub fn validate(&self) -> Result<(), String> {
        if self.email.trim().is_empty() || !self.email.validate_email() {
            return Err("Email inválido".into());
        }
        Ok(())
    }
}

pub struct AppState {
    pub register_user_use_case: RegisterUserUseCase,
}

#[utoipa::path(post, path = "/user/register", responses((status = CREATED, body = RegisterUserDto)))]
pub async fn api_register_user(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterUserDto>,
) -> Result<StatusCode, (StatusCode, Json<String>)> {
    if let Err(e) = payload.validate() {
        return Err((StatusCode::BAD_REQUEST, Json(e)));
    }

    let birthdate = chrono::NaiveDate::from_str(&payload.birthdate)
        .unwrap_or_else(|_| chrono::NaiveDate::from_ymd_opt(2001, 1, 1).unwrap());

    let input = RegisterUserInput {
        name: payload.name,
        email: payload.email,
        document: payload.document,
        password: payload.password,
        birthdate,
        login_type: payload.login_type,
        user_type: payload.user_type,
    };

    match state.register_user_use_case.execute(input).await {
        Ok(_) => Ok(StatusCode::CREATED),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, Json(e))),
    }
}
