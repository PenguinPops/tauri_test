use crate::domain::license::License;
use crate::application::traits::LicenseRepository;
use std::sync::Arc;

pub struct LicenseService {
    repo: Arc<dyn LicenseRepository>,
}

impl LicenseService {
    pub fn new(repo: Arc<dyn LicenseRepository>) -> Self {
        Self {repo}
    }

    pub async fn create_license(&self, email: String) -> Result<License, String> {
        let license = License::new(email);
        self.repo.save(license.clone()).await.map_err(|e| e.to_string())?;
        Ok(license)
    }

    pub async fn list_licenses(&self) -> Result<Vec<License>, String> {
        self.repo.find_all().await.map_err(|e| e.to_string())
    }
}