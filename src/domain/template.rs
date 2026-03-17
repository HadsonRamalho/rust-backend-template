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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EncryptionType {
    Bcrypt,
    Argon2,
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
    pub encryption: EncryptionType,
    pub include_user_domain: bool,
    pub include_login: bool,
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
            encryption: EncryptionType::Bcrypt,
            include_user_domain: true,
            include_login: true,
            include_docs: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = BackendConfig::default();
        assert_eq!(config.database, DatabaseType::Postgres);
        assert_eq!(config.auth, AuthType::JWT);
        assert_eq!(config.encryption, EncryptionType::Bcrypt);
        assert!(config.include_user_domain);
        assert!(config.include_login);
        assert!(config.include_docs);
    }
}
