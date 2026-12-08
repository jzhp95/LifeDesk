use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use tauri::State;
use uuid::Uuid;

use crate::core::db::open_sqlite_pool;
use crate::core::error::{AppError, AppResult};
use crate::core::paths::DataPaths;
use crate::core::state::AppState;

const BACKUP_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentManifestItem {
    pub relative_path: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub schema_version: u32,
    pub app_version: String,
    pub created_at: String,
    pub db_sha256: String,
    pub db_size_bytes: u64,
    pub attachments: Vec<AttachmentManifestItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummaryDto {
    pub name: String,
    pub created_at: String,
    pub db_sha256: String,
    pub total_size_bytes: u64,
    pub attachments_count: usize,
}

fn sha256_file(path: &Path) -> AppResult<(String, u64)> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    let mut total = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((hex::encode(hasher.finalize()), total))
}

fn collect_and_copy_attachments(
    src_root: &Path,
    dst_root: &Path,
) -> AppResult<Vec<AttachmentManifestItem>> {
    let mut items = Vec::new();
    if !src_root.exists() {
        return Ok(items);
    }

    fn walk(
        base: &Path,
        current: &Path,
        dst_root: &Path,
        items: &mut Vec<AttachmentManifestItem>,
    ) -> AppResult<()> {
        for entry in fs::read_dir(current)? {
            let entry = entry?;
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() {
                return Err(AppError::Security("附件目录不允许符号链接".to_string()));
            }
            if meta.is_dir() {
                walk(base, &path, dst_root, items)?;
            } else if meta.is_file() {
                let rel = path
                    .strip_prefix(base)
                    .map_err(|_| AppError::Backup("计算附件相对路径失败".to_string()))?;
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                let dst = DataPaths::resolve_safe_child(dst_root, &rel_str)?;
                if let Some(parent) = dst.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(&path, &dst)?;
                let (hash, size) = sha256_file(&dst)?;
                items.push(AttachmentManifestItem {
                    relative_path: rel_str,
                    sha256: hash,
                    size_bytes: size,
                });
            }
        }
        Ok(())
    }

    fs::create_dir_all(dst_root)?;
    walk(src_root, src_root, dst_root, &mut items)?;
    Ok(items)
}

async fn verify_sqlite_file(db_path: &Path) -> AppResult<()> {
    let pool = open_sqlite_pool(db_path).await?;

    let integrity: (String,) = sqlx::query_as("PRAGMA integrity_check;")
        .fetch_one(&pool)
        .await?;
    if integrity.0.to_lowercase() != "ok" {
        pool.close().await;
        return Err(AppError::Backup(format!(
            "数据库完整性检查失败: {}",
            integrity.0
        )));
    }

    let fk_rows = sqlx::query("PRAGMA foreign_key_check;")
        .fetch_all(&pool)
        .await?;
    pool.close().await;

    if !fk_rows.is_empty() {
        return Err(AppError::Backup("数据库外键约束检查未通过".to_string()));
    }
    Ok(())
}

pub async fn create_backup(pool: &SqlitePool, paths: &DataPaths) -> AppResult<BackupSummaryDto> {
    let now = Utc::now();
    let stamp = now.format("%Y%m%d-%H%M%S").to_string();
    let short_id = Uuid::new_v4().to_string()[..8].to_string();
    let final_name = format!("backup-{stamp}-{short_id}");

    let staging_dir = paths.backups_dir.join(format!(".tmp-{short_id}"));
    let final_dir = paths.backups_dir.join(&final_name);
    fs::create_dir_all(&staging_dir)?;

    let res: AppResult<BackupSummaryDto> = async {
        let staging_db = staging_dir.join("personal.db");
        let escaped_path = staging_db.to_string_lossy().replace('\'', "''");
        let vacuum_sql = format!("VACUUM INTO '{escaped_path}'");
        sqlx::query(&vacuum_sql).execute(pool).await?;

        verify_sqlite_file(&staging_db).await?;
        let (db_sha256, db_size_bytes) = sha256_file(&staging_db)?;

        let staging_attachments = staging_dir.join("attachments");
        let attachments =
            collect_and_copy_attachments(&paths.attachments_dir, &staging_attachments)?;

        let total_size_bytes =
            db_size_bytes + attachments.iter().map(|a| a.size_bytes).sum::<u64>();
        let attachments_count = attachments.len();

        let manifest = BackupManifest {
            schema_version: BACKUP_SCHEMA_VERSION,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            created_at: now.to_rfc3339(),
            db_sha256: db_sha256.clone(),
            db_size_bytes,
            attachments,
        };

        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| AppError::Backup(format!("生成备份清单失败: {e}")))?;
        fs::write(staging_dir.join("manifest.json"), manifest_json)?;

        fs::rename(&staging_dir, &final_dir)?;

        Ok(BackupSummaryDto {
            name: final_name,
            created_at: manifest.created_at,
            db_sha256,
            total_size_bytes,
            attachments_count,
        })
    }
    .await;

    if res.is_err() {
        let _ = fs::remove_dir_all(&staging_dir);
    }

    res
}

pub fn list_backups(paths: &DataPaths) -> AppResult<Vec<BackupSummaryDto>> {
    let mut entries = Vec::new();
    if !paths.backups_dir.exists() {
        return Ok(entries);
    }

    for entry in fs::read_dir(&paths.backups_dir)? {
        let entry = entry?;
        let path = entry.path();
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if name.starts_with('.') || !path.is_dir() {
            continue;
        }
        let manifest_path = path.join("manifest.json");
        if !manifest_path.is_file() {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&manifest_path) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_str::<BackupManifest>(&raw) else {
            continue;
        };

        let total_size_bytes = manifest.db_size_bytes
            + manifest
                .attachments
                .iter()
                .map(|a| a.size_bytes)
                .sum::<u64>();
        entries.push(BackupSummaryDto {
            name,
            created_at: manifest.created_at,
            db_sha256: manifest.db_sha256,
            total_size_bytes,
            attachments_count: manifest.attachments.len(),
        });
    }

    entries.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(entries)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> AppResult<()> {
    fs::create_dir_all(dst)?;
    if !src.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            return Err(AppError::Security("恢复目录中不允许符号链接".to_string()));
        }
        let target = dst.join(entry.file_name());
        if meta.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else if meta.is_file() {
            fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

fn remove_wal_sidecars(db_file: &Path) {
    let base = db_file.to_string_lossy();
    let _ = fs::remove_file(PathBuf::from(format!("{base}-wal")));
    let _ = fs::remove_file(PathBuf::from(format!("{base}-shm")));
}

pub async fn restore_backup(state: &AppState, backup_name: &str) -> AppResult<()> {
    let backup_dir = DataPaths::resolve_safe_child(&state.paths.backups_dir, backup_name)?;
    if !backup_dir.is_dir() {
        return Err(AppError::NotFound("指定的备份目录不存在".to_string()));
    }

    let manifest_path = backup_dir.join("manifest.json");
    if !manifest_path.is_file() {
        return Err(AppError::Backup("备份缺少 manifest.json 清单".to_string()));
    }
    let manifest_raw = fs::read_to_string(&manifest_path)?;
    let manifest: BackupManifest = serde_json::from_str(&manifest_raw)
        .map_err(|e| AppError::Backup(format!("备份清单损坏: {e}")))?;

    if manifest.schema_version != BACKUP_SCHEMA_VERSION {
        return Err(AppError::Backup(format!(
            "不支持的备份清单版本: {}",
            manifest.schema_version
        )));
    }

    let backup_db = backup_dir.join("personal.db");
    if !backup_db.is_file() {
        return Err(AppError::Backup("备份缺少 personal.db 文件".to_string()));
    }
    let (actual_db_hash, _) = sha256_file(&backup_db)?;
    if actual_db_hash != manifest.db_sha256 {
        return Err(AppError::Backup(
            "备份数据库 SHA-256 校验不匹配，拒绝恢复".to_string(),
        ));
    }

    let backup_attachments = backup_dir.join("attachments");
    for item in &manifest.attachments {
        let att_path = DataPaths::resolve_safe_child(&backup_attachments, &item.relative_path)?;
        if !att_path.is_file() {
            return Err(AppError::Backup(format!(
                "备份缺少附件文件: {}",
                item.relative_path
            )));
        }
        let (hash, _) = sha256_file(&att_path)?;
        if hash != item.sha256 {
            return Err(AppError::Backup(format!(
                "备份附件校验和损坏: {}",
                item.relative_path
            )));
        }
    }

    // Verify backup DB in isolated temp directory before touching active DB
    let verify_id = Uuid::new_v4().to_string()[..8].to_string();
    let verify_dir = state.paths.backups_dir.join(format!(".verify-{verify_id}"));
    fs::create_dir_all(&verify_dir)?;
    let verify_db = verify_dir.join("personal.db");
    let verify_res = async {
        fs::copy(&backup_db, &verify_db)?;
        verify_sqlite_file(&verify_db).await
    }
    .await;
    let _ = fs::remove_dir_all(&verify_dir);
    verify_res?;

    // Acquire exclusive pool lock, close current pool, keep safety copy, swap, and reopen
    let mut pool_guard = state.pool.write().await;
    pool_guard.close().await;

    let guard_dir = state
        .paths
        .backups_dir
        .join(format!(".pre-restore-{verify_id}"));
    fs::create_dir_all(&guard_dir)?;
    let guard_db = guard_dir.join("personal.db");
    let guard_attachments = guard_dir.join("attachments");

    if state.paths.db_file.is_file() {
        fs::copy(&state.paths.db_file, &guard_db)?;
    }
    copy_dir_recursive(&state.paths.attachments_dir, &guard_attachments)?;

    let swap_res: AppResult<SqlitePool> = async {
        remove_wal_sidecars(&state.paths.db_file);
        fs::copy(&backup_db, &state.paths.db_file)?;

        if state.paths.attachments_dir.exists() {
            fs::remove_dir_all(&state.paths.attachments_dir)?;
        }
        copy_dir_recursive(&backup_attachments, &state.paths.attachments_dir)?;

        open_sqlite_pool(&state.paths.db_file).await
    }
    .await;

    match swap_res {
        Ok(new_pool) => {
            *pool_guard = new_pool;
            let _ = fs::remove_dir_all(&guard_dir);
            Ok(())
        }
        Err(err) => {
            // Roll back to pre-restore snapshot
            remove_wal_sidecars(&state.paths.db_file);
            if guard_db.is_file() {
                let _ = fs::copy(&guard_db, &state.paths.db_file);
            }
            if state.paths.attachments_dir.exists() {
                let _ = fs::remove_dir_all(&state.paths.attachments_dir);
            }
            let _ = copy_dir_recursive(&guard_attachments, &state.paths.attachments_dir);
            if let Ok(restored_old) = open_sqlite_pool(&state.paths.db_file).await {
                *pool_guard = restored_old;
            }
            let _ = fs::remove_dir_all(&guard_dir);
            Err(AppError::Backup(format!(
                "恢复失败，已自动回滚原数据: {err}"
            )))
        }
    }
}

#[tauri::command]
pub async fn list_backups_cmd(state: State<'_, AppState>) -> AppResult<Vec<BackupSummaryDto>> {
    list_backups(&state.paths)
}

#[tauri::command]
pub async fn create_backup_cmd(state: State<'_, AppState>) -> AppResult<BackupSummaryDto> {
    let pool = state.pool().await;
    create_backup(&pool, &state.paths).await
}

#[tauri::command]
pub async fn restore_backup_cmd(state: State<'_, AppState>, backup_name: String) -> AppResult<()> {
    restore_backup(&state, &backup_name).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::accounts::domain::{AccountKind, CreateAccountInput};
    use crate::modules::accounts::service::{create_account, list_accounts};
    use tempfile::TempDir;

    #[tokio::test]
    async fn backup_and_restore_preserve_consistency_and_reject_corrupted_backup() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = DataPaths::from_root(tmp.path().to_path_buf()).expect("paths");
        let pool = open_sqlite_pool(&paths.db_file).await.expect("open db");
        let state = AppState::new(paths.clone(), pool);

        // Create initial account A
        {
            let p = state.pool().await;
            create_account(
                &p,
                CreateAccountInput {
                    name: "备份前账户".to_string(),
                    kind: AccountKind::Asset,
                    subtype: "bank".to_string(),
                    currency: "CNY".to_string(),
                    opening_balance_minor: 50_000,
                    occurred_on: Some("2026-12-01".to_string()),
                },
            )
            .await
            .expect("create A");
        }

        // Create backup while DB is active
        let backup = {
            let p = state.pool().await;
            create_backup(&p, &state.paths)
                .await
                .expect("create backup")
        };

        // Mutate DB after backup (create account B)
        {
            let p = state.pool().await;
            create_account(
                &p,
                CreateAccountInput {
                    name: "备份后账户".to_string(),
                    kind: AccountKind::Asset,
                    subtype: "cash".to_string(),
                    currency: "CNY".to_string(),
                    opening_balance_minor: 10_000,
                    occurred_on: Some("2026-12-02".to_string()),
                },
            )
            .await
            .expect("create B");
        }

        // Corrupt a copy of backup and ensure restore rejects it without overwriting active DB
        let corrupted_dir = paths.backups_dir.join("backup-corrupted");
        copy_dir_recursive(&paths.backups_dir.join(&backup.name), &corrupted_dir)
            .expect("copy backup");
        fs::write(corrupted_dir.join("personal.db"), b"corrupted bytes").expect("corrupt");

        let corrupt_err = restore_backup(&state, "backup-corrupted").await;
        assert!(corrupt_err.is_err());

        // Active DB must still have both accounts
        {
            let p = state.pool().await;
            let accounts = list_accounts(&p, false, false).await.expect("list");
            assert_eq!(accounts.len(), 2);
        }

        // Restore valid backup and verify DB reverts to 1 account
        restore_backup(&state, &backup.name)
            .await
            .expect("restore valid");
        {
            let p = state.pool().await;
            let accounts = list_accounts(&p, false, false)
                .await
                .expect("list after restore");
            assert_eq!(accounts.len(), 1);
            assert_eq!(accounts[0].name, "备份前账户");
            assert_eq!(accounts[0].balance_minor, 50_000);
        }
    }
}
