use crate::domain::template::{BackendConfig, DatabaseType, AuthType};
use std::error;

pub type AppResult<T> = std::result::Result<T, Box<dyn error::Error>>;

#[derive(Debug, PartialEq, Eq)]
pub enum CurrentField {
    ProjectName,
    ProjectDescription,
    Database,
    Auth,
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
            CurrentField::Auth => CurrentField::Docs,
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
            CurrentField::Docs => CurrentField::Auth,
            CurrentField::Submit => CurrentField::Docs,
        };
    }

    pub fn toggle_docs(&mut self) {
        self.config.include_docs = !self.config.include_docs;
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
}
