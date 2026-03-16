use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DatabaseType {
    Postgres,
    Sqlite,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AuthType {
    JWT,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendConfig {
    pub metadata: ProjectMetadata,
    pub database: DatabaseType,
    pub auth: AuthType,
    pub include_docs: bool,
}

impl Default for BackendConfig {
    fn default() -> Self {
        Self {
            metadata: ProjectMetadata {
                name: "my-backend".to_string(),
                description: "A new backend project".to_string(),
            },
            database: DatabaseType::Postgres,
            auth: AuthType::JWT,
            include_docs: true,
        }
    }
}
