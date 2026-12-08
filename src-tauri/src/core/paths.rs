use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone)]
pub struct DataPaths {
    pub root: PathBuf,
    pub data_dir: PathBuf,
    pub db_file: PathBuf,
    pub attachments_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub exports_dir: PathBuf,
    pub logs_dir: PathBuf,
}

impl DataPaths {
    pub fn from_root(root: PathBuf) -> AppResult<Self> {
        let data_dir = root.join("data");
        let attachments_dir = root.join("attachments");
        let backups_dir = root.join("backups");
        let exports_dir = root.join("exports");
        let logs_dir = root.join("logs");

        for dir in [
            &root,
            &data_dir,
            &attachments_dir,
            &backups_dir,
            &exports_dir,
            &logs_dir,
        ] {
            fs::create_dir_all(dir)?;
        }

        let canonical_root = fs::canonicalize(&root)?;

        Ok(Self {
            root: canonical_root.clone(),
            data_dir: canonical_root.join("data"),
            db_file: canonical_root.join("data").join("personal.db"),
            attachments_dir: canonical_root.join("attachments"),
            backups_dir: canonical_root.join("backups"),
            exports_dir: canonical_root.join("exports"),
            logs_dir: canonical_root.join("logs"),
        })
    }

    /// Resolve a relative path inside a trusted directory, rejecting traversal and symlink escapes.
    pub fn resolve_safe_child(base_dir: &Path, relative: &str) -> AppResult<PathBuf> {
        if relative.trim().is_empty() {
            return Err(AppError::Security("路径不能为空".to_string()));
        }

        let rel_path = Path::new(relative);
        if rel_path.is_absolute() {
            return Err(AppError::Security("禁止使用绝对路径".to_string()));
        }

        for comp in rel_path.components() {
            match comp {
                Component::Normal(_) => {}
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(AppError::Security("检测到非法路径穿越或前缀".to_string()));
                }
            }
        }

        let canonical_base = fs::canonicalize(base_dir)?;
        let candidate = canonical_base.join(rel_path);

        if candidate.exists() {
            let meta = fs::symlink_metadata(&candidate)?;
            if meta.file_type().is_symlink() {
                return Err(AppError::Security("禁止符号链接逃逸".to_string()));
            }
            let canonical_target = fs::canonicalize(&candidate)?;
            if !canonical_target.starts_with(&canonical_base) {
                return Err(AppError::Security("目标路径超出允许根目录".to_string()));
            }
        }

        Ok(candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn initializes_all_required_subdirectories() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = DataPaths::from_root(tmp.path().join("PersonalOS")).expect("init paths");

        assert!(paths.data_dir.is_dir());
        assert!(paths.attachments_dir.is_dir());
        assert!(paths.backups_dir.is_dir());
        assert!(paths.exports_dir.is_dir());
        assert!(paths.logs_dir.is_dir());
        assert_eq!(paths.db_file, paths.data_dir.join("personal.db"));
    }

    #[test]
    fn rejects_path_traversal_and_absolute_paths() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = DataPaths::from_root(tmp.path().to_path_buf()).expect("init paths");

        assert!(DataPaths::resolve_safe_child(&paths.backups_dir, "../data/personal.db").is_err());
        assert!(DataPaths::resolve_safe_child(&paths.backups_dir, "/etc/passwd").is_err());
        assert!(DataPaths::resolve_safe_child(&paths.backups_dir, "").is_err());

        let valid = DataPaths::resolve_safe_child(&paths.backups_dir, "backup-01.zip")
            .expect("valid relative path");
        assert!(valid.starts_with(&paths.backups_dir));
    }
}
