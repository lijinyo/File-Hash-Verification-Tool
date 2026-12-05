use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use chrono::Local;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use crate::error::{AppError, AppResult};
use crate::file_scanner::{self, ScanResult};
use crate::task_manager::{
    cpu_cores, default_concurrency, HashFileInput, HashOptions, TaskManager, DEFAULT_BUFFER_SIZE,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    pub cpu_cores: usize,
    pub default_concurrency: usize,
    pub default_buffer_size: usize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportEntry {
    pub path: String,
    pub size: u64,
    pub md5: String,
    pub sha256: String,
    pub checked_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub path: String,
    pub format: String,
    pub entries: Vec<ExportEntry>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportReceipt {
    pub path: String,
    pub count: usize,
    pub bytes: usize,
}

#[tauri::command]
pub fn get_runtime_info() -> RuntimeInfo {
    RuntimeInfo {
        cpu_cores: cpu_cores(),
        default_concurrency: default_concurrency(),
        default_buffer_size: DEFAULT_BUFFER_SIZE,
    }
}

#[tauri::command]
pub async fn scan_paths(paths: Vec<String>) -> Result<ScanResult, String> {
    tauri::async_runtime::spawn_blocking(move || file_scanner::scan_paths(&paths))
        .await
        .map_err(|error| format!("扫描任务异常：{error}"))?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn start_hashing(
    app: AppHandle,
    manager: State<'_, TaskManager>,
    task_id: String,
    files: Vec<HashFileInput>,
    options: Option<HashOptions>,
) -> Result<String, String> {
    manager.start(app, task_id.clone(), files, options.unwrap_or_default())?;
    Ok(task_id)
}

#[tauri::command]
pub fn cancel_hashing(manager: State<'_, TaskManager>) -> bool {
    manager.cancel()
}

#[tauri::command]
pub async fn export_manifest(request: ExportRequest) -> Result<ExportReceipt, String> {
    tauri::async_runtime::spawn_blocking(move || write_manifest(request))
        .await
        .map_err(|error| format!("导出任务异常：{error}"))?
        .map_err(|error| error.to_string())
}

fn write_manifest(request: ExportRequest) -> AppResult<ExportReceipt> {
    if request.path.trim().is_empty() {
        return Err(AppError::Invalid("请选择导出文件路径".into()));
    }
    if request.entries.is_empty() {
        return Err(AppError::Invalid("没有可导出的校验结果".into()));
    }

    let format = request.format.trim().to_ascii_lowercase();
    let content = match format.as_str() {
        "csv" => build_csv(&request.entries),
        "txt" => build_text(&request.entries),
        _ => {
            return Err(AppError::Invalid(format!(
                "不支持的导出格式：{}",
                request.format
            )))
        }
    };

    let path = PathBuf::from(&request.path);
    fs::write(&path, content.as_bytes())
        .with_context(|| format!("无法写入 {}", path.display()))
        .map_err(|error| AppError::Export(format!("{error:#}")))?;

    Ok(ExportReceipt {
        path: request.path,
        count: request.entries.len(),
        bytes: content.len(),
    })
}

fn build_text(entries: &[ExportEntry]) -> String {
    let mut output = String::from("\u{feff}");
    let exported_at = Local::now().format("%Y-%m-%d %H:%M:%S");

    let _ = writeln!(output, "智验助手 · 文件校验清单");
    let _ = writeln!(output, "导出时间：{exported_at}");
    let _ = writeln!(output, "文件数量：{}", entries.len());
    let _ = writeln!(output, "生成工具：智验助手 v0.1.0");
    let _ = writeln!(
        output,
        "------------------------------------------------------------\r"
    );

    for (index, entry) in entries.iter().enumerate() {
        let _ = writeln!(output, "文件路径：{}", entry.path);
        let _ = writeln!(
            output,
            "文件大小：{}（{} 字节）",
            human_size(entry.size),
            entry.size
        );
        let _ = writeln!(output, "MD5：{}", value_or_unchecked(&entry.md5));
        let _ = writeln!(output, "SHA256：{}", value_or_unchecked(&entry.sha256));
        let _ = writeln!(
            output,
            "校验时间：{}",
            value_or_unchecked(&entry.checked_at)
        );

        if index + 1 < entries.len() {
            let _ = writeln!(
                output,
                "------------------------------------------------------------\r"
            );
        }
    }

    output
}

fn build_csv(entries: &[ExportEntry]) -> String {
    let mut output = String::from("\u{feff}");
    let _ = writeln!(output, "文件路径,文件大小(字节),MD5,SHA256,校验时间\r");

    for entry in entries {
        let _ = writeln!(
            output,
            "{},{},{},{},{}\r",
            csv_field(&entry.path),
            entry.size,
            csv_field(&entry.md5),
            csv_field(&entry.sha256),
            csv_field(&entry.checked_at)
        );
    }

    output
}

fn value_or_unchecked(value: &str) -> &str {
    if value.trim().is_empty() {
        "未计算"
    } else {
        value
    }
}

fn csv_field(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    if bytes == 0 {
        return "0 B".into();
    }

    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    if unit == 0 {
        format!("{bytes} B")
    } else if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else if value >= 10.0 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str) -> ExportEntry {
        ExportEntry {
            path: path.into(),
            size: 1536,
            md5: "abc".into(),
            sha256: "def".into(),
            checked_at: "2026-12-05T10:00:00+08:00".into(),
        }
    }

    #[test]
    fn escapes_csv_values() {
        let content = build_csv(&[entry("C:\\a,b\"c.txt")]);
        assert!(content.contains("\"C:\\a,b\"\"c.txt\""));
        assert!(content.starts_with('\u{feff}'));
    }

    #[test]
    fn formats_human_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1.50 KB");
    }
}
