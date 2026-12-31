use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use serde::Serialize;
use tracing_subscriber::EnvFilter;

pub fn mask_secret(input: &str) -> String {
    if input.len() <= 8 {
        return "***".into();
    }
    format!("{}***{}", &input[..4], &input[input.len() - 4..])
}

pub fn init_logging(log_dir: &str, level: &str) -> tracing_appender::non_blocking::WorkerGuard {
    std::fs::create_dir_all(log_dir).ok();
    let file_appender = tracing_appender::rolling::daily(log_dir, "app.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    let filter = EnvFilter::try_new(level).unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(non_blocking)
        .with_ansi(false)
        .try_init();
    guard
}

#[derive(Debug, Clone, Serialize)]
pub struct LogFileInfo {
    pub name: String,
    pub size: u64,
    pub modified_at: Option<String>,
}

fn collect_log_files(
    dir: &Path,
    base: &Path,
    out: &mut Vec<(String, PathBuf, u64, Option<String>)>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_log_files(&path, base, out);
        } else if entry
            .file_name()
            .to_str()
            .map(|n| n.contains(".log"))
            .unwrap_or(false)
        {
            let meta = entry.metadata().ok();
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let modified = meta.and_then(|m| m.modified().ok()).map(|t| {
                let dt: DateTime<Local> = t.into();
                dt.format("%Y-%m-%d %H:%M:%S").to_string()
            });
            let rel = path
                .strip_prefix(base)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| path.to_string_lossy().to_string());
            out.push((rel.clone(), path, size, modified));
        }
    }
}

pub fn list_log_files(log_dir: &str) -> Vec<LogFileInfo> {
    let base = PathBuf::from(log_dir);
    let mut entries = Vec::new();
    collect_log_files(&base, &base, &mut entries);
    entries.sort_by(|a, b| b.3.cmp(&a.3));
    entries
        .into_iter()
        .map(|(name, _path, size, modified)| LogFileInfo {
            name,
            size,
            modified_at: modified,
        })
        .collect()
}

pub fn read_log_lines(
    log_dir: &str,
    file: Option<&str>,
    level: Option<&str>,
    keyword: Option<&str>,
    limit: usize,
) -> Result<Vec<String>, String> {
    let base = PathBuf::from(log_dir);
    let target_path = if let Some(file) = file {
        let candidate = base.join(file);
        // 防止路径穿越
        let normalized = candidate
            .components()
            .fold(PathBuf::new(), |mut acc, comp| {
                match comp {
                    std::path::Component::ParentDir => {
                        acc.pop();
                    }
                    std::path::Component::CurDir => {}
                    other => acc.push(other.as_os_str()),
                }
                acc
            });
        if !normalized.starts_with(&base) || !normalized.exists() {
            return Err("日志文件不存在".into());
        }
        normalized
    } else {
        let files = list_log_files(log_dir);
        let latest = files.first().ok_or_else(|| "暂无日志文件".to_string())?;
        base.join(&latest.name)
    };

    let content =
        std::fs::read_to_string(&target_path).map_err(|e| format!("读取日志失败: {e}"))?;
    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    if let Some(level) = level {
        if !level.is_empty() && level != "ALL" {
            let upper = level.to_uppercase();
            lines.retain(|l| l.contains(&upper) || l.to_uppercase().contains(&upper));
        }
    }
    if let Some(kw) = keyword {
        if !kw.is_empty() {
            lines.retain(|l| l.to_lowercase().contains(&kw.to_lowercase()));
        }
    }
    if lines.len() > limit {
        lines = lines.split_off(lines.len() - limit);
    }
    Ok(lines)
}

/// 清理超过保留天数的日志文件
pub fn clean_old_logs(log_dir: &str, retention_days: i64) {
    if retention_days <= 0 {
        return;
    }
    fn remove_recursive(dir: &Path, retention_days: i64) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    remove_recursive(&path, retention_days);
                    let _ = std::fs::remove_dir(&path);
                } else if let Ok(meta) = entry.metadata() {
                    if let Ok(modified) = meta.modified() {
                        if let Ok(elapsed) = modified.elapsed() {
                            if elapsed.as_secs() > (retention_days as u64) * 86400 {
                                let _ = std::fs::remove_file(&path);
                            }
                        }
                    }
                }
            }
        }
    }
    remove_recursive(&PathBuf::from(log_dir), retention_days);
}
