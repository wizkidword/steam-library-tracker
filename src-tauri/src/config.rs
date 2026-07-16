use std::collections::HashMap;
use std::fs;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use keyring::Entry;
use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;
use tauri::{AppHandle, Manager};

use crate::error::AppError;

const SERVICE_NAME: &str = "steam-library-tracker";
const STEAM_API_KEY: &str = "steam_api_key";
const ITAD_API_KEY: &str = "itad_api_key";
const STEAM_ID_SETTING: &str = "steam_id";
const DISCOUNT_THRESHOLD_SETTING: &str = "default_discount_threshold";
const DEFAULT_DISCOUNT_THRESHOLD: i64 = 50;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupStatusDto {
    pub steam_id: String,
    pub default_discount_threshold: i64,
    pub has_steam_api_key: bool,
    pub has_itad_api_key: bool,
}

#[derive(Debug, Clone)]
pub struct RefreshCredentials {
    pub steam_id: String,
    pub steam_api_key: String,
    pub itad_api_key: String,
}

#[async_trait]
pub trait SecretStore: Clone + Send + Sync {
    async fn set_secret(&self, key: &str, value: &str) -> Result<(), AppError>;
    async fn has_secret(&self, key: &str) -> Result<bool, AppError>;
    async fn get_secret(&self, key: &str) -> Result<Option<String>, AppError>;
}

#[async_trait]
pub trait SettingsStore: Clone + Send + Sync {
    async fn set_value(&self, key: &str, value: &str) -> Result<(), AppError>;
    async fn get_value(&self, key: &str) -> Result<Option<String>, AppError>;
}

#[derive(Clone, Default)]
pub struct InMemorySecrets {
    values: Arc<Mutex<HashMap<String, String>>>,
}

#[async_trait]
impl SecretStore for InMemorySecrets {
    async fn set_secret(&self, key: &str, value: &str) -> Result<(), AppError> {
        self.values
            .lock()
            .map_err(|error| AppError::Config(error.to_string()))?
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    async fn has_secret(&self, key: &str) -> Result<bool, AppError> {
        Ok(self
            .values
            .lock()
            .map_err(|error| AppError::Config(error.to_string()))?
            .contains_key(key))
    }

    async fn get_secret(&self, key: &str) -> Result<Option<String>, AppError> {
        Ok(self
            .values
            .lock()
            .map_err(|error| AppError::Config(error.to_string()))?
            .get(key)
            .cloned())
    }
}

#[derive(Clone, Default)]
pub struct InMemorySettings {
    values: Arc<Mutex<HashMap<String, String>>>,
}

#[async_trait]
impl SettingsStore for InMemorySettings {
    async fn set_value(&self, key: &str, value: &str) -> Result<(), AppError> {
        self.values
            .lock()
            .map_err(|error| AppError::Config(error.to_string()))?
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    async fn get_value(&self, key: &str) -> Result<Option<String>, AppError> {
        Ok(self
            .values
            .lock()
            .map_err(|error| AppError::Config(error.to_string()))?
            .get(key)
            .cloned())
    }
}

#[derive(Clone, Default)]
pub struct KeyringSecrets;

#[async_trait]
impl SecretStore for KeyringSecrets {
    async fn set_secret(&self, key: &str, value: &str) -> Result<(), AppError> {
        Entry::new(SERVICE_NAME, key)
            .map_err(|error| AppError::Config(error.to_string()))?
            .set_password(value)
            .map_err(|error| AppError::Config(error.to_string()))
    }

    async fn has_secret(&self, key: &str) -> Result<bool, AppError> {
        Ok(self.get_secret(key).await?.is_some())
    }

    async fn get_secret(&self, key: &str) -> Result<Option<String>, AppError> {
        match Entry::new(SERVICE_NAME, key)
            .map_err(|error| AppError::Config(error.to_string()))?
            .get_password()
        {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(AppError::Config(error.to_string())),
        }
    }
}

#[derive(Clone)]
pub struct SqliteSettings {
    pool: SqlitePool,
}

impl SqliteSettings {
    pub async fn from_app(app: &AppHandle) -> Result<Self, AppError> {
        let data_dir = app
            .path()
            .app_data_dir()
            .map_err(|error| AppError::Config(error.to_string()))?;
        fs::create_dir_all(&data_dir).map_err(|error| AppError::Config(error.to_string()))?;

        let options = SqliteConnectOptions::new()
            .filename(data_dir.join("steam-library-tracker.sqlite"))
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .map_err(|error| AppError::Database(error.to_string()))?;

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|error| AppError::Database(error.to_string()))?;

        Ok(Self { pool })
    }
}

#[async_trait]
impl SettingsStore for SqliteSettings {
    async fn set_value(&self, key: &str, value: &str) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO settings (key, value)
             VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        )
        .bind(key)
        .bind(value)
        .execute(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(())
    }

    async fn get_value(&self, key: &str) -> Result<Option<String>, AppError> {
        sqlx::query_scalar::<_, String>("SELECT value FROM settings WHERE key = ?1")
            .bind(key)
            .fetch_optional(&self.pool)
            .await
            .map_err(|error| AppError::Database(error.to_string()))
    }
}

#[derive(Clone)]
pub struct SettingsService<S: SecretStore, T: SettingsStore> {
    secrets: S,
    settings: T,
}

impl<S: SecretStore, T: SettingsStore> SettingsService<S, T> {
    pub fn new(secrets: S, settings: T) -> Self {
        Self { secrets, settings }
    }

    pub async fn save_setup(
        &self,
        steam_id: &str,
        steam_api_key: &str,
        itad_api_key: &str,
        threshold: i64,
    ) -> Result<(), AppError> {
        if steam_id.trim().is_empty() {
            return Err(AppError::Config("SteamID is required".into()));
        }

        let steam_api_key = steam_api_key.trim();
        let itad_api_key = itad_api_key.trim();

        if steam_api_key.is_empty() {
            if !self.secrets.has_secret(STEAM_API_KEY).await? {
                return Err(AppError::Config("Steam Web API key is required".into()));
            }
        } else {
            self.secrets
                .set_secret(STEAM_API_KEY, steam_api_key)
                .await?;
        }

        if itad_api_key.is_empty() {
            if !self.secrets.has_secret(ITAD_API_KEY).await? {
                return Err(AppError::Config(
                    "IsThereAnyDeal API key is required".into(),
                ));
            }
        } else {
            self.secrets.set_secret(ITAD_API_KEY, itad_api_key).await?;
        }

        self.settings
            .set_value(STEAM_ID_SETTING, steam_id.trim())
            .await?;
        self.settings
            .set_value(DISCOUNT_THRESHOLD_SETTING, &threshold.to_string())
            .await?;

        Ok(())
    }

    pub async fn load_setup(&self) -> Result<SetupStatusDto, AppError> {
        let threshold = self
            .settings
            .get_value(DISCOUNT_THRESHOLD_SETTING)
            .await?
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(DEFAULT_DISCOUNT_THRESHOLD);

        Ok(SetupStatusDto {
            steam_id: self
                .settings
                .get_value(STEAM_ID_SETTING)
                .await?
                .unwrap_or_default(),
            default_discount_threshold: threshold,
            has_steam_api_key: self.secrets.has_secret(STEAM_API_KEY).await?,
            has_itad_api_key: self.secrets.has_secret(ITAD_API_KEY).await?,
        })
    }

    pub async fn load_refresh_credentials(&self) -> Result<RefreshCredentials, AppError> {
        let setup = self.load_setup().await?;
        if setup.steam_id.trim().is_empty() {
            return Err(AppError::Config(
                "SteamID is required before refresh".into(),
            ));
        }

        let steam_api_key = self
            .secrets
            .get_secret(STEAM_API_KEY)
            .await?
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                AppError::Config("Steam Web API key is required before refresh".into())
            })?;
        let itad_api_key = self
            .secrets
            .get_secret(ITAD_API_KEY)
            .await?
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                AppError::Config("IsThereAnyDeal API key is required before refresh".into())
            })?;

        Ok(RefreshCredentials {
            steam_id: setup.steam_id,
            steam_api_key,
            itad_api_key,
        })
    }

    pub async fn load_itad_api_key(&self) -> Result<String, AppError> {
        self.secrets
            .get_secret(ITAD_API_KEY)
            .await?
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                AppError::Config("IsThereAnyDeal API key is required before search".into())
            })
    }
}

impl SettingsService<InMemorySecrets, InMemorySettings> {
    pub fn for_tests(secrets: InMemorySecrets) -> Self {
        Self::new(secrets, InMemorySettings::default())
    }
}

impl SettingsService<KeyringSecrets, SqliteSettings> {
    pub async fn for_app(app: &AppHandle) -> Result<Self, AppError> {
        Ok(Self::new(
            KeyringSecrets,
            SqliteSettings::from_app(app).await?,
        ))
    }
}
