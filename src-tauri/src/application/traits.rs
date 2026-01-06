use crate::domain::license::License;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait LicenseRepository: Send + Sync {
    async fn save(&self, license: License) -> Result<()>;
    async fn find_all(&self) -> Result<Vec<License>>;
}