use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum LicenseStatus {
    Active,
    Revoked,
    Expired,
}

impl From<String> for LicenseStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "Revoked" => LicenseStatus::Revoked,
            "Expired" => LicenseStatus::Expired,
            _ => LicenseStatus::Active
        }
    }
}

impl ToString for LicenseStatus {
    fn to_string(&self) -> String {
        match self {
            LicenseStatus::Active => "Active".to_string(),
            LicenseStatus::Revoked => "Revoked".to_string(),
            LicenseStatus::Expired => "Expired".to_string()
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct License {
    pub id: String,
    pub user_email: String,
    pub license_key: String,
    #[sqlx(try_from = "String")]
    pub status: LicenseStatus,
}

impl License {
    pub fn new(email: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            user_email: email,
            license_key: Uuid::new_v4().to_string().replace("-","").to_uppercase(),
            status: LicenseStatus::Active,
        }
    }
}