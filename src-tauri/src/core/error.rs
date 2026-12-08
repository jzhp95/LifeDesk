use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Serialize)]
pub struct IpcError {
    pub code: String,
    pub message: String,
    pub field: Option<String>,
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("validation error ({field:?}): {message}")]
    Validation {
        field: Option<String>,
        message: String,
    },
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("security violation: {0}")]
    Security(String),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("backup error: {0}")]
    Backup(String),
}

impl AppError {
    pub fn validation(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Validation {
            field: Some(field.into()),
            message: message.into(),
        }
    }

    pub fn to_ipc(&self) -> IpcError {
        match self {
            Self::Validation { field, message } => IpcError {
                code: "VALIDATION_ERROR".to_string(),
                message: message.clone(),
                field: field.clone(),
            },
            Self::NotFound(msg) => IpcError {
                code: "NOT_FOUND".to_string(),
                message: msg.clone(),
                field: None,
            },
            Self::Conflict(msg) => IpcError {
                code: "CONFLICT".to_string(),
                message: msg.clone(),
                field: None,
            },
            Self::Security(msg) => IpcError {
                code: "SECURITY_ERROR".to_string(),
                message: msg.clone(),
                field: None,
            },
            Self::Database(err) => IpcError {
                code: "DATABASE_ERROR".to_string(),
                message: format!("数据库操作失败: {err}"),
                field: None,
            },
            Self::Migration(err) => IpcError {
                code: "MIGRATION_ERROR".to_string(),
                message: format!("数据库迁移失败（已保留原库）: {err}"),
                field: None,
            },
            Self::Io(err) => IpcError {
                code: "IO_ERROR".to_string(),
                message: format!("文件读写失败: {err}"),
                field: None,
            },
            Self::Backup(msg) => IpcError {
                code: "BACKUP_ERROR".to_string(),
                message: msg.clone(),
                field: None,
            },
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_ipc().serialize(serializer)
    }
}

pub type AppResult<T> = Result<T, AppError>;
