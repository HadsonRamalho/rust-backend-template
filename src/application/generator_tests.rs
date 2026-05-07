#[cfg(test)]
mod tests {
    use crate::application::generator::TemplateGenerator;
    use crate::domain::template::{BackendConfig, DatabaseType, AuthType, ProjectMetadata, EncryptionType};
    use std::fs;
    use std::process::Command;
    use std::path::PathBuf;

    async fn run_generation_test(config: BackendConfig, test_name: &str) {
        let base_path = PathBuf::from("test_output").join(test_name);
        if base_path.exists() {
            fs::remove_dir_all(&base_path).unwrap();
        }
        fs::create_dir_all(&base_path).unwrap();

        let generator = TemplateGenerator::new(config.clone(), base_path.clone());
        generator.generate().await.expect("Failed to generate project");

        let project_path = base_path.join(&config.metadata.name);
        
        let output = Command::new("cargo")
            .arg("check")
            .current_dir(&project_path)
            .output()
            .expect("Failed to run cargo check");

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            panic!("Cargo check failed for {}:\n{}", test_name, stderr);
        }

        
        fs::remove_dir_all(&base_path).ok();
    }

    #[tokio::test]
    async fn test_generate_full() {
        let config = BackendConfig::default();
        run_generation_test(config, "full").await;
    }

    #[tokio::test]
    async fn test_generate_minimal() {
        let config = BackendConfig {
            metadata: ProjectMetadata {
                name: "minimal-api".to_string(),
                description: "minimal".to_string(),
            },
            database: DatabaseType::None,
            auth: AuthType::None,
            encryption: EncryptionType::Bcrypt,
            include_user_domain: false,
            include_login: false,
            include_docs: false,
        };
        run_generation_test(config, "minimal").await;
    }

    #[tokio::test]
    async fn test_generate_only_db() {
        let config = BackendConfig {
            metadata: ProjectMetadata {
                name: "db-only-api".to_string(),
                description: "db only".to_string(),
            },
            database: DatabaseType::Postgres,
            auth: AuthType::None,
            encryption: EncryptionType::Bcrypt,
            include_user_domain: false,
            include_login: false,
            include_docs: true,
        };
        run_generation_test(config, "db_only").await;
    }
}
