use crate::domain::template::{BackendConfig, DatabaseType, AuthType, EncryptionType};
use std::error;

pub type AppResult<T> = std::result::Result<T, Box<dyn error::Error>>;

#[derive(Debug, PartialEq, Eq)]
pub enum CurrentField {
    ProjectName,
    ProjectDescription,
    Database,
    Auth,
    Encryption,
    UserDomain,
    LoginSystem,
    Docs,
    Submit,
}

#[derive(Debug)]
pub struct App {
    pub running: bool,
    pub config: BackendConfig,
    pub current_field: CurrentField,
    pub database_index: usize,
    pub auth_index: usize,
    pub encryption_index: usize,
    pub show_popup: bool,
    pub message: String,
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            config: BackendConfig::default(),
            current_field: CurrentField::ProjectName,
            database_index: 0,
            auth_index: 0,
            encryption_index: 0,
            show_popup: false,
            message: String::new(),
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn next_field(&mut self) {
        self.current_field = match self.current_field {
            CurrentField::ProjectName => CurrentField::ProjectDescription,
            CurrentField::ProjectDescription => CurrentField::Database,
            CurrentField::Database => CurrentField::Auth,
            CurrentField::Auth => CurrentField::Encryption,
            CurrentField::Encryption => CurrentField::UserDomain,
            CurrentField::UserDomain => CurrentField::LoginSystem,
            CurrentField::LoginSystem => CurrentField::Docs,
            CurrentField::Docs => CurrentField::Submit,
            CurrentField::Submit => CurrentField::ProjectName,
        };
    }

    pub fn prev_field(&mut self) {
        self.current_field = match self.current_field {
            CurrentField::ProjectName => CurrentField::Submit,
            CurrentField::ProjectDescription => CurrentField::ProjectName,
            CurrentField::Database => CurrentField::ProjectDescription,
            CurrentField::Auth => CurrentField::Database,
            CurrentField::Encryption => CurrentField::Auth,
            CurrentField::UserDomain => CurrentField::Encryption,
            CurrentField::LoginSystem => CurrentField::UserDomain,
            CurrentField::Docs => CurrentField::LoginSystem,
            CurrentField::Submit => CurrentField::Docs,
        };
    }

    pub fn toggle_docs(&mut self) {
        self.config.include_docs = !self.config.include_docs;
    }

    pub fn toggle_user_domain(&mut self) {
        self.config.include_user_domain = !self.config.include_user_domain;
    }

    pub fn toggle_login_system(&mut self) {
        self.config.include_login = !self.config.include_login;
    }

    pub fn update_database(&mut self) {
        self.database_index = (self.database_index + 1) % 3;
        self.config.database = match self.database_index {
            0 => DatabaseType::Postgres,
            1 => DatabaseType::Sqlite,
            _ => DatabaseType::None,
        };
    }

    pub fn update_auth(&mut self) {
        self.auth_index = (self.auth_index + 1) % 2;
        self.config.auth = match self.auth_index {
            0 => AuthType::JWT,
            _ => AuthType::None,
        };
    }

    pub fn update_encryption(&mut self) {
        self.encryption_index = (self.encryption_index + 1) % 2;
        self.config.encryption = match self.encryption_index {
            0 => EncryptionType::Bcrypt,
            _ => EncryptionType::Argon2,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_navigation() {
        let mut app = App::new();
        assert_eq!(app.current_field, CurrentField::ProjectName);
        app.next_field();
        assert_eq!(app.current_field, CurrentField::ProjectDescription);
        app.prev_field();
        assert_eq!(app.current_field, CurrentField::ProjectName);
    }

    #[test]
    fn test_app_field_cycle() {
        let mut app = App::new();
        for _ in 0..8 {
            app.next_field();
        }
        assert_eq!(app.current_field, CurrentField::Submit);
        app.next_field();
        assert_eq!(app.current_field, CurrentField::ProjectName);
    }

    #[test]
    fn test_config_toggles() {
        let mut app = App::new();
        
        assert!(app.config.include_docs);
        app.toggle_docs();
        assert!(!app.config.include_docs);
        
        assert!(app.config.include_user_domain);
        app.toggle_user_domain();
        assert!(!app.config.include_user_domain);

        assert!(app.config.include_login);
        app.toggle_login_system();
        assert!(!app.config.include_login);
    }

    #[test]
    fn test_database_cycle() {
        let mut app = App::new();
        assert_eq!(app.config.database, DatabaseType::Postgres);
        app.update_database();
        assert_eq!(app.config.database, DatabaseType::Sqlite);
        app.update_database();
        assert_eq!(app.config.database, DatabaseType::None);
        app.update_database();
        assert_eq!(app.config.database, DatabaseType::Postgres);
    }

    #[test]
    fn test_auth_cycle() {
        let mut app = App::new();
        assert_eq!(app.config.auth, AuthType::JWT);
        app.update_auth();
        assert_eq!(app.config.auth, AuthType::None);
        app.update_auth();
        assert_eq!(app.config.auth, AuthType::JWT);
    }

    #[test]
    fn test_encryption_cycle() {
        let mut app = App::new();
        assert_eq!(app.config.encryption, EncryptionType::Bcrypt);
        app.update_encryption();
        assert_eq!(app.config.encryption, EncryptionType::Argon2);
        app.update_encryption();
        assert_eq!(app.config.encryption, EncryptionType::Bcrypt);
    }
}
