use crate::application::repositories::user::UserRepository;
use crate::domain::entities::user::User;
use std::sync::Arc;
use uuid::Uuid;
use chrono::NaiveDate;
use crate::infrastructure::config::{validators::format_document, crypto::{password_hash, random_public_id}};

pub struct RegisterUserInput {
    pub name: String,
    pub email: String,
    pub document: String,
    pub password: String,
    pub birthdate: NaiveDate,
    pub login_type: String,
    pub user_type: String,
}

pub struct RegisterUserUseCase {
    user_repo: Arc<dyn UserRepository>,
}

impl RegisterUserUseCase {
    pub fn new(user_repo: Arc<dyn UserRepository>) -> Self {
        Self { user_repo }
    }

    pub async fn run(&self, input: RegisterUserInput) -> Result<(), String> {
        let formatted_document = format_document(&input.document)?;
        let hashed_password = password_hash(input.password.trim());

        let user = User {
            id: Uuid::new_v4(),
            public_id: random_public_id(),
            name: input.name.trim().to_string(),
            email: input.email.trim().to_string(),
            document: formatted_document,
            password: hashed_password,
            birthdate: input.birthdate,
            login_type: input.login_type.trim().to_string(),
            user_type: input.user_type.trim().to_string(),
            is_active: true,
            create_date: chrono::Utc::now().naive_utc(),
            update_date: chrono::Utc::now().naive_utc(),
            deletion_date: None,
        };

        self.user_repo.save(&user).await
    }
}
