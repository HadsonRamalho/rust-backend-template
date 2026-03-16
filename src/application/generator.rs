use crate::domain::template::BackendConfig;
use std::path::{Path, PathBuf};
use std::fs;
use anyhow::Result;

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

        self.copy_base_template(&project_path)?;
        self.apply_config(&project_path)?;

        Ok(())
    }

    fn copy_base_template(&self, dest: &Path) -> Result<()> {
        let template_src = Path::new("templates/backend");
        self.copy_dir_all(template_src, dest)?;
        Ok(())
    }

    fn copy_dir_all(&self, src: &Path, dst: &Path) -> Result<()> {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            if ty.is_dir() {
                self.copy_dir_all(&entry.path(), &dst.join(entry.file_name()))?;
            } else {
                fs::copy(entry.path(), dst.join(entry.file_name()))?;
            }
        }
        Ok(())
    }

    fn apply_config(&self, _project_path: &Path) -> Result<()> {
        Ok(())
    }
}
