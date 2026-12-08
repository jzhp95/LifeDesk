use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::validate_currency;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsDto {
    pub theme: ThemeMode,
    pub base_currency: String,
    pub timezone: String,
    pub data_root: String,
    pub app_version: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsInput {
    pub theme: ThemeMode,
    pub base_currency: String,
    pub timezone: String,
}

pub fn validate_settings_input(input: &UpdateSettingsInput) -> AppResult<UpdateSettingsInput> {
    let base_currency = validate_currency(&input.base_currency)?;
    let timezone = input.timezone.trim().to_string();
    if timezone.is_empty() || timezone.len() > 64 {
        return Err(AppError::validation("timezone", "请输入有效的时区名称"));
    }

    Ok(UpdateSettingsInput {
        theme: input.theme,
        base_currency,
        timezone,
    })
}
