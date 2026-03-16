use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use chrono::NaiveDate;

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

#[derive(Serialize, Deserialize)]
pub struct UpdateUserDto {
    pub name: String,
    pub email: String,
    pub document: String,
    pub birthdate: NaiveDate,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct LoginUserDto {
    pub email: String,
    pub password: String,
}
