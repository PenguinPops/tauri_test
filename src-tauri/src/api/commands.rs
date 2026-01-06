use tauri::State;
use crate::application::service::LicenseService;
use crate::domain::license::License;

#[tauri::command]
pub async fn create_license(
    service: State<'_, LicenseService>,
    email: String
) -> Result<License, String> {
    service.create_license(email).await
}

#[tauri::command]
pub async fn list_licenses(
    service: State<'_, LicenseService>
) -> Result<Vec<License>, String> {
    service.list_licenses().await
}