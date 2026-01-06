use crate::application::traits::LicenseRepository;
use crate::domain::license::License;
use anyhow::Result;
use async_trait::async_trait;
use sqlx::PgPool;

pub struct PostgresRepository {
    pool: PgPool,
}

impl PostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl LicenseRepository for PostgresRepository {
    async fn save(&self, license: License) -> Result<()> {
        sqlx::query("INSERT INTO licenses (id, user_email, license_key, status) VALUES ($1, $2, $3, $4)")
            .bind(license.id)
            .bind(license.user_email)
            .bind(license.license_key)
            .bind(license.status.to_string())
            .execute(&self.pool)
            .await?;
        
        Ok(())
    }

    async fn find_all(&self) -> Result<Vec<License>> {
        let recs = sqlx::query_as::<_, License>("SELECT id, user_email, license_key, status FROM licenses")
            .fetch_all(&self.pool)
            .await?;

        Ok(recs)
    }
}