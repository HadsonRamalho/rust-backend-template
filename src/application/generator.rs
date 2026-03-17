use crate::domain::template::{BackendConfig, DatabaseType, AuthType};
use std::path::{Path, PathBuf};
use std::fs;
use anyhow::Result;
use include_dir::{include_dir, Dir};

static TEMPLATES_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/backend");

pub struct TemplateGenerator {
    config: BackendConfig,
    base_path: PathBuf,
}

impl TemplateGenerator {
    pub fn new(config: BackendConfig, base_path: PathBuf) -> Self {
        Self { config, base_path }
    }

    pub async fn generate(&self) -> Result<()> {
        let project_path = self.base_path.join(&self.config.metadata.name);
        if project_path.exists() {
            fs::remove_dir_all(&project_path)?;
        }
        fs::create_dir_all(&project_path)?;

        self.extract_embedded_template(&project_path)?;
        self.apply_config(&project_path)?;

        Ok(())
    }

    fn extract_embedded_template(&self, dest: &Path) -> Result<()> {
        for file in TEMPLATES_DIR.files() {
            let path = dest.join(file.path());
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, file.contents())?;
        }
        for dir in TEMPLATES_DIR.dirs() {
            let path = dest.join(dir.path());
            fs::create_dir_all(path)?;
            self.extract_dir(dir, dest)?;
        }
        Ok(())
    }

    fn extract_dir(&self, dir: &Dir<'_>, dest: &Path) -> Result<()> {
        for file in dir.files() {
            let path = dest.join(file.path());
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, file.contents())?;
        }
        for sub_dir in dir.dirs() {
            self.extract_dir(sub_dir, dest)?;
        }
        Ok(())
    }

    fn apply_config(&self, project_path: &Path) -> Result<()> {
        let routes_mod = project_path.join("src/infrastructure/web/routes/mod.rs");

        if !self.config.include_user_domain {
            self.remove_user_domain(project_path, &routes_mod)?;
        }

        if !self.config.include_docs {
            self.remove_docs(project_path, &routes_mod)?;
        }

        if self.config.database == DatabaseType::None {
            self.remove_database(project_path, &routes_mod)?;
        }

        if self.config.auth == AuthType::None {
            self.remove_auth(project_path, &routes_mod)?;
        }

        self.update_cargo_toml(project_path)?;
        Ok(())
    }

    fn remove_user_domain(&self, project_path: &Path, routes_mod: &Path) -> Result<()> {
        let paths = [
            "src/domain/entities/user.rs",
            "src/application/repositories/user.rs",
            "src/application/use_cases/user",
            "src/infrastructure/persistence/user",
            "src/infrastructure/web/handlers/user.rs",
            "src/infrastructure/web/routes/user.rs",
            "src/infrastructure/web/dtos/user.rs",
        ];
        for p in paths {
            let full = project_path.join(p);
            if full.is_dir() { fs::remove_dir_all(full).ok(); } else { fs::remove_file(full).ok(); }
        }

        let mods = [
            "src/domain/entities/mod.rs",
            "src/application/repositories/mod.rs",
            "src/application/use_cases/mod.rs",
            "src/infrastructure/persistence/mod.rs",
            "src/infrastructure/web/handlers/mod.rs",
            "src/infrastructure/web/routes/mod.rs",
            "src/infrastructure/web/dtos/mod.rs",
        ];
        for m in mods {
            self.remove_line_from_file(&project_path.join(m), "pub mod user;")?;
        }

        self.remove_marker_block(routes_mod, "user-imports")?;
        self.remove_marker_block(routes_mod, "user-routes")?;
        self.remove_line_from_file(routes_mod, "pub mod user;")?;
        
        let docs_mod = project_path.join("src/infrastructure/web/routes/docs.rs");
        self.remove_line_from_file(&docs_mod, "use crate::infrastructure::web::dtos::user")?;
        self.remove_line_from_file(&docs_mod, "crate::infrastructure::web::handlers::user")?;
        self.remove_line_from_file(&docs_mod, "RegisterUserDto, LoginUserDto")?;

        Ok(())
    }

    fn remove_docs(&self, project_path: &Path, routes_mod: &Path) -> Result<()> {
        fs::remove_file(project_path.join("src/infrastructure/web/routes/docs.rs")).ok();
        self.remove_marker_block(routes_mod, "docs-imports")?;
        self.remove_marker_block(routes_mod, "docs-routes")?;
        self.remove_line_from_file(routes_mod, "pub mod docs;")?;
        Ok(())
    }

    fn remove_database(&self, project_path: &Path, routes_mod: &Path) -> Result<()> {
        fs::remove_file(project_path.join("src/infrastructure/persistence/schema.rs")).ok();
        fs::remove_file(project_path.join("src/infrastructure/config/database.rs")).ok();
        
        self.remove_line_from_file(&project_path.join("src/infrastructure/persistence/mod.rs"), "pub mod schema;")?;
        self.remove_line_from_file(&project_path.join("src/infrastructure/config/mod.rs"), "pub mod database;")?;
        
        self.remove_marker_block(routes_mod, "db-imports")?;
        self.remove_marker_block(routes_mod, "db-init")?;
        self.remove_marker_block(routes_mod, "db-connection")?;
        self.remove_marker_block(routes_mod, "protected-routes")?; 
        Ok(())
    }

    fn remove_auth(&self, project_path: &Path, routes_mod: &Path) -> Result<()> {
        fs::remove_file(project_path.join("src/infrastructure/web/jwt.rs")).ok();
        fs::remove_file(project_path.join("src/infrastructure/web/middleware/jwt.rs")).ok();
        
        self.remove_line_from_file(&project_path.join("src/infrastructure/web/mod.rs"), "pub mod jwt;")?;
        self.remove_line_from_file(&project_path.join("src/infrastructure/web/middleware/mod.rs"), "pub mod jwt;")?;
        
        self.remove_marker_block(routes_mod, "auth-imports")?;
        self.remove_marker_block(routes_mod, "protected-routes")?;

        let crypto_path = project_path.join("src/infrastructure/config/crypto.rs");
        self.remove_line_from_file(&crypto_path, "use pwhash::bcrypt;")?;
        self.remove_marker_block(&crypto_path, "password-hash")?;
        Ok(())
    }

    fn remove_marker_block(&self, path: &Path, marker: &str) -> Result<()> {
        if !path.exists() { return Ok(()); }
        let content = fs::read_to_string(path)?;
        let mut final_lines = Vec::new();
        let mut skipping = false;
        let start_marker = format!("@marker:{}", marker);
        let end_marker = format!("@end:{}", marker);

        for line in content.lines() {
            if line.contains(&start_marker) {
                skipping = true;
                continue;
            }
            if line.contains(&end_marker) {
                skipping = false;
                continue;
            }
            if !skipping {
                final_lines.push(line);
            }
        }
        fs::write(path, final_lines.join("\n"))?;
        Ok(())
    }

    fn remove_line_from_file(&self, path: &Path, pattern: &str) -> Result<()> {
        if !path.exists() { return Ok(()); }
        let content = fs::read_to_string(path)?;
        let new_content: Vec<&str> = content.lines().filter(|l| !l.contains(pattern)).collect();
        fs::write(path, new_content.join("\n"))?;
        Ok(())
    }

    fn update_cargo_toml(&self, project_path: &Path) -> Result<()> {
        let path = project_path.join("Cargo.toml");
        let content = fs::read_to_string(&path)?;
        let mut final_lines = Vec::new();
        let mut skip_block = false;

        for line in content.lines() {
            let mut should_skip = false;
            if self.config.database == DatabaseType::None {
                if line.contains("diesel") || line.contains("pq-sys") || line.contains("tokio-postgres") || line.contains("postgres-rustls") || line.contains("\"postgres\"") {
                    should_skip = true;
                    if line.contains('{') && !line.contains('}') { skip_block = true; }
                }
            }
            if self.config.auth == AuthType::None {
                if line.contains("jsonwebtoken") || line.contains("pwhash") { should_skip = true; }
            }

            if !should_skip && !skip_block {
                final_lines.push(line);
            }
            if skip_block && line.contains('}') { skip_block = false; }
        }
        fs::write(path, final_lines.join("\n"))?;
        Ok(())
    }
}
