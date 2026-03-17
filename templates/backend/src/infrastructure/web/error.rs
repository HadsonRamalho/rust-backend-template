use serde::Serialize;
use thiserror::Error;

#[derive(Error, Debug, Serialize)]
pub enum ApiError {
    #[error("Error processing your request: {0}")]
    Request(String),

    #[error("Error while trying to connect to the database: {0}")]
    DatabaseConnection(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Email not found")]
    EmailNotFound,

    #[error("User is not active")]
    NotActiveUser,

    #[error("Invalid password")]
    InvalidPassword,

    #[error("Missing frontend URL")]
    FrontendUrl,

    #[error("User not found")]
    UserNotFound,

    #[error("Missing token")]
    MissingToken,

    #[error("Invalid token")]
    InvalidToken,

    #[error("Invalid token format: {0}")]
    InvalidTokenFormat(String),

    #[error("Error creating token: {0}")]
    CreateToken(String),
}
