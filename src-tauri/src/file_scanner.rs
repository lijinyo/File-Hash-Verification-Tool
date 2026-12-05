use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use walkdir::WalkDir;

use crate::error::{AppError, AppResult};

/// 单个待校验文件。
///
/// `path` 是用于界面展示与导出清单的“可读路径”（已去掉 Windows verbatim 前缀）；
/// `fs_path` 保留规范化后的真实路径，用于兼容超长路径下的文件打开。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedFile {
    pub path: String,
    pub fs_path: String,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedFile {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub files: Vec<ScannedFile>,
    pub skipped: Vec<SkippedFile>,
}

/// 递归扫描文件与文件夹。
///
/// 规则：
/// - 仅接受常规文件和目录，软链接一律跳过；
/// - 目录递归扫描，不跟随软链接；
/// - 无权限 / 元数据读取失败的项记录到 `skipped`，不中断整体扫描；
/// - 对同一文件的多路径表示进行去重。
pub fn scan_paths(paths: &[String]) -> AppResult<ScanResult> {
    if paths.is_empty() {
        return Err(AppError::Invalid("没有收到需要扫描的路径".into()));
    }

    let mut result = ScanResult::default();
    let mut seen: HashSet<String> = HashSet::new();

    for raw in paths {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }

        let input_path = PathBuf::from(raw);
        let metadata = match fs::symlink_metadata(&input_path) {
            Ok(metadata) => metadata,
            Err(error) => {
                result.skipped.push(SkippedFile {
                    path: raw.to_string(),
                    reason: format!("无法读取路径信息：{error}"),
                });
                continue;
            }
        };

        let file_type = metadata.file_type();

        if file_type.is_symlink() {
            result.skipped.push(SkippedFile {
                path: raw.to_string(),
                reason: "已跳过软链接".into(),
            });
            continue;
        }

        if file_type.is_file() {
            let canonical = canonical_or_original(&input_path);
            add_file(&canonical, &mut result, &mut seen);
            continue;
        }

        if file_type.is_dir() {
            let canonical = canonical_or_original(&input_path);
            scan_directory(&canonical, &mut result, &mut seen);
            continue;
        }

        result.skipped.push(SkippedFile {
            path: raw.to_string(),
            reason: "不是常规文件或文件夹".into(),
        });
    }

    result.files.sort_by(|left, right| {
        left.path
            .to_lowercase()
            .cmp(&right.path.to_lowercase())
            .then_with(|| left.path.cmp(&right.path))
    });

    Ok(result)
}

fn scan_directory(root: &Path, result: &mut ScanResult, seen: &mut HashSet<String>) {
    let walker = WalkDir::new(root)
        .follow_links(false)
        .sort_by_file_name()
        .into_iter();

    for entry in walker {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                let path = error
                    .path()
                    .map(clean_display_path)
                    .unwrap_or_else(|| clean_display_path(root));
                result.skipped.push(SkippedFile {
                    path,
                    reason: format!("无法读取目录项：{error}"),
                });
                continue;
            }
        };

        let file_type = entry.file_type();
        if file_type.is_file() {
            add_file(entry.path(), result, seen);
        }
        // 目录自身、软链接与其他特殊文件静默跳过。
    }
}

fn add_file(path: &Path, result: &mut ScanResult, seen: &mut HashSet<String>) {
    let key = dedupe_key(path);
    if !seen.insert(key) {
        return;
    }

    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            result.skipped.push(SkippedFile {
                path: clean_display_path(path),
                reason: format!("无法读取文件信息：{error}"),
            });
            return;
        }
    };

    if !metadata.is_file() {
        return;
    }

    let name = path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| clean_display_path(path));

    result.files.push(ScannedFile {
        path: clean_display_path(path),
        fs_path: path.to_string_lossy().into_owned(),
        name,
        size: metadata.len(),
    });
}

fn canonical_or_original(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn dedupe_key(path: &Path) -> String {
    let value = path.to_string_lossy();
    #[cfg(windows)]
    {
        value.to_lowercase()
    }
    #[cfg(not(windows))]
    {
        value.into_owned()
    }
}

/// 去掉 Windows canonicalize 产生的 `\\?\` / `\\?\UNC\` 前缀，便于界面展示。
fn clean_display_path(path: &Path) -> String {
    let value = path.to_string_lossy();

    #[cfg(windows)]
    {
        if let Some(rest) = value.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{rest}");
        }
        if let Some(rest) = value.strip_prefix(r"\\?\") {
            return rest.to_string();
        }
    }

    value.into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir() -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!("zhiyan-hash-scan-{suffix}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn scans_nested_files_and_ignores_directories() {
        let root = unique_temp_dir();
        let nested = root.join("nested");
        fs::create_dir_all(&nested).expect("create nested dir");
        fs::write(root.join("a.txt"), b"a").expect("write a");
        fs::write(nested.join("b.txt"), b"bb").expect("write b");
        fs::write(root.join("中文 文件.txt"), b"ccc").expect("write unicode");

        let result = scan_paths(&[root.to_string_lossy().into_owned()]).expect("scan");
        assert_eq!(result.files.len(), 3);
        assert_eq!(result.files.iter().map(|file| file.size).sum::<u64>(), 6);
        assert!(result.files.iter().all(|file| !file.fs_path.is_empty()));
        assert!(result
            .files
            .iter()
            .any(|file| file.path.contains("中文 文件.txt")));

        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn deduplicates_overlapping_inputs() {
        let root = unique_temp_dir();
        let file = root.join("same.txt");
        fs::write(&file, b"same").expect("write file");

        let input = file.to_string_lossy().into_owned();
        let result = scan_paths(&[input.clone(), input]).expect("scan");
        assert_eq!(result.files.len(), 1);

        fs::remove_dir_all(root).ok();
    }
}
