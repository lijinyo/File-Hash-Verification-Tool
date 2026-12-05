use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use md5::Md5;
use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct HashOutcome {
    pub md5: String,
    pub sha256: String,
}

#[derive(Debug, Error)]
pub enum HashError {
    #[error("任务已取消")]
    Cancelled,

    #[error("无法打开文件：{source}")]
    Open {
        #[source]
        source: io::Error,
    },

    #[error("读取文件时发生错误：{source}")]
    Read {
        #[source]
        source: io::Error,
    },
}

/// 以固定大小缓冲区流式计算文件的 MD5 与 SHA256。
///
/// - 不会将整个文件读入内存；
/// - 每个分块都会检查取消标记，停止请求可在一到两个分块内生效；
/// - `on_progress` 接收本次实际读取的字节数，供任务层累计进度。
pub fn hash_file<F>(
    path: &Path,
    buffer_size: usize,
    cancel: &AtomicBool,
    mut on_progress: F,
) -> Result<HashOutcome, HashError>
where
    F: FnMut(u64),
{
    if cancel.load(Ordering::Relaxed) {
        return Err(HashError::Cancelled);
    }

    let mut file = File::open(path).map_err(|source| HashError::Open { source })?;
    let mut md5 = Md5::new();
    let mut sha256 = Sha256::new();
    let mut buffer = vec![0_u8; buffer_size.max(1024)];

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(HashError::Cancelled);
        }

        let read = file
            .read(&mut buffer)
            .map_err(|source| HashError::Read { source })?;

        if read == 0 {
            break;
        }

        let chunk = &buffer[..read];
        md5.update(chunk);
        sha256.update(chunk);
        on_progress(read as u64);
    }

    Ok(HashOutcome {
        md5: format!("{:x}", md5.finalize()),
        sha256: format!("{:x}", sha256.finalize()),
    })
}

/// 兼容旧任务数据：没有传入 `fsPath` 时使用展示路径。
pub fn open_path(display_path: &str, fs_path: Option<&str>) -> PathBuf {
    match fs_path {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => PathBuf::from(display_path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::AtomicBool;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_file(name: &str, content: &[u8]) -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let path = std::env::temp_dir().join(format!("zhiyan-hash-{suffix}-{name}"));
        fs::write(&path, content).expect("write temp file");
        path
    }

    #[test]
    fn computes_known_hashes() {
        let path = temp_file("hello.txt", b"hello world");
        let cancel = AtomicBool::new(false);
        let mut progress = 0_u64;

        let outcome =
            hash_file(&path, 8 * 1024, &cancel, |bytes| progress += bytes).expect("hash file");

        assert_eq!(outcome.md5, "5eb63bbbe01eeed093cb22bb8f5acdc3");
        assert_eq!(
            outcome.sha256,
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
        assert_eq!(progress, 11);

        fs::remove_file(path).ok();
    }

    #[test]
    fn honors_cancel_before_reading() {
        let path = temp_file("cancel.txt", b"content");
        let cancel = AtomicBool::new(true);

        let error = hash_file(&path, 4096, &cancel, |_| {}).expect_err("must cancel");
        assert!(matches!(error, HashError::Cancelled));

        fs::remove_file(path).ok();
    }
}
