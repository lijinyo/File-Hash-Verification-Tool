use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use chrono::{Local, SecondsFormat};
use rayon::prelude::*;
use rayon::ThreadPoolBuilder;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::hasher::{hash_file, open_path, HashError};

pub const EVENT_FILE_START: &str = "hash-file-start";
pub const EVENT_FILE_RESULT: &str = "hash-file-result";
pub const EVENT_PROGRESS: &str = "hash-progress";
pub const EVENT_FINISHED: &str = "hash-finished";

pub const DEFAULT_BUFFER_SIZE: usize = 8 * 1024;
const MAX_BUFFER_SIZE: usize = 4 * 1024 * 1024;
const MAX_CONCURRENCY: usize = 64;
const PROGRESS_INTERVAL_MS: u64 = 80;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HashFileInput {
    pub path: String,
    pub fs_path: String,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HashOptions {
    pub concurrency: Option<usize>,
    pub buffer_size: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FileStartPayload {
    task_id: String,
    path: String,
    name: String,
    size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FileResultPayload {
    task_id: String,
    path: String,
    md5: Option<String>,
    sha256: Option<String>,
    size: u64,
    duration_ms: u64,
    finished_at: String,
    error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProgressPayload {
    task_id: String,
    total: u64,
    completed: u64,
    failed: u64,
    processed_bytes: u64,
    total_bytes: u64,
    elapsed_ms: u64,
    running_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FinishedPayload {
    task_id: String,
    cancelled: bool,
    total: u64,
    completed: u64,
    failed: u64,
    elapsed_ms: u64,
    error: Option<String>,
}

struct ActiveTask {
    task_id: String,
    cancel: Arc<AtomicBool>,
}

/// 同一时间只允许一个校验任务。TaskManager 可安全地在多个线程间克隆。
#[derive(Clone, Default)]
pub struct TaskManager {
    inner: Arc<Mutex<Option<ActiveTask>>>,
}

impl TaskManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(
        &self,
        app: AppHandle,
        task_id: String,
        files: Vec<HashFileInput>,
        options: HashOptions,
    ) -> Result<(), String> {
        if task_id.trim().is_empty() {
            return Err("任务标识不能为空".into());
        }
        if files.is_empty() {
            return Err("没有可校验的文件".into());
        }

        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut slot = lock_unpoisoned(&self.inner);
            if slot.is_some() {
                return Err("已有校验任务正在运行，请先等待结束或停止任务".into());
            }
            *slot = Some(ActiveTask {
                task_id: task_id.clone(),
                cancel: Arc::clone(&cancel),
            });
        }

        let manager = self.clone();
        let thread_task_id = task_id.clone();
        let finish_task_id = task_id.clone();
        let task_app = app.clone();
        let panic_app = app.clone();
        let panic_task_id = task_id.clone();
        let total = files.len() as u64;
        let panic_started = Instant::now();

        let spawn_result = thread::Builder::new()
            .name(format!("zhiyan-hash-{task_id}"))
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(move || {
                    run_task(task_app, thread_task_id, files, options, cancel);
                }));

                if result.is_err() {
                    emit_finished(
                        &panic_app,
                        FinishedPayload {
                            task_id: panic_task_id,
                            cancelled: false,
                            total,
                            completed: 0,
                            failed: total,
                            elapsed_ms: elapsed_ms(panic_started),
                            error: Some("校验任务发生内部异常，已安全终止".into()),
                        },
                    );
                }

                manager.finish(&finish_task_id);
            });

        if let Err(error) = spawn_result {
            self.finish(&task_id);
            return Err(format!("无法创建校验线程：{error}"));
        }

        Ok(())
    }

    pub fn cancel(&self) -> bool {
        let slot = lock_unpoisoned(&self.inner);
        match slot.as_ref() {
            Some(task) => {
                task.cancel.store(true, Ordering::Relaxed);
                true
            }
            None => false,
        }
    }

    fn finish(&self, task_id: &str) {
        let mut slot = lock_unpoisoned(&self.inner);
        let matches = slot
            .as_ref()
            .map(|task| task.task_id == task_id)
            .unwrap_or(false);
        if matches {
            *slot = None;
        }
    }
}

fn run_task(
    app: AppHandle,
    task_id: String,
    files: Vec<HashFileInput>,
    options: HashOptions,
    cancel: Arc<AtomicBool>,
) {
    let started = Instant::now();
    let total = files.len() as u64;
    let total_bytes = files.iter().map(|file| file.size).sum::<u64>();
    let processed_bytes = Arc::new(AtomicU64::new(0));
    let completed = Arc::new(AtomicU64::new(0));
    let failed = Arc::new(AtomicU64::new(0));
    let running_files: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let last_emit_ms = Arc::new(AtomicU64::new(0));

    let concurrency = options
        .concurrency
        .unwrap_or_else(default_concurrency)
        .clamp(1, MAX_CONCURRENCY);
    let buffer_size = options
        .buffer_size
        .unwrap_or(DEFAULT_BUFFER_SIZE)
        .clamp(1024, MAX_BUFFER_SIZE);

    let pool = match ThreadPoolBuilder::new()
        .num_threads(concurrency)
        .thread_name(|index| format!("zhiyan-hash-worker-{index}"))
        .build()
    {
        Ok(pool) => pool,
        Err(error) => {
            emit_finished(
                &app,
                FinishedPayload {
                    task_id: task_id.clone(),
                    cancelled: false,
                    total,
                    completed: 0,
                    failed: total,
                    elapsed_ms: elapsed_ms(started),
                    error: Some(format!("无法创建计算线程池：{error}")),
                },
            );
            return;
        }
    };

    let report_progress: Arc<dyn Fn(bool) + Send + Sync> = {
        let app = app.clone();
        let task_id = task_id.clone();
        let processed_bytes = Arc::clone(&processed_bytes);
        let completed = Arc::clone(&completed);
        let failed = Arc::clone(&failed);
        let running_files = Arc::clone(&running_files);
        let last_emit_ms = Arc::clone(&last_emit_ms);

        Arc::new(move |force: bool| {
            let now = epoch_millis();
            if !force {
                let previous = last_emit_ms.load(Ordering::Relaxed);
                if now.saturating_sub(previous) < PROGRESS_INTERVAL_MS {
                    return;
                }
                if last_emit_ms
                    .compare_exchange(previous, now, Ordering::Relaxed, Ordering::Relaxed)
                    .is_err()
                {
                    return;
                }
            } else {
                last_emit_ms.store(now, Ordering::Relaxed);
            }

            let names = {
                let guard = lock_unpoisoned(&running_files);
                guard
                    .iter()
                    .take(12)
                    .map(|(_, name)| name.clone())
                    .collect::<Vec<_>>()
            };

            let payload = ProgressPayload {
                task_id: task_id.clone(),
                total,
                completed: completed.load(Ordering::Relaxed),
                failed: failed.load(Ordering::Relaxed),
                processed_bytes: processed_bytes.load(Ordering::Relaxed),
                total_bytes,
                elapsed_ms: elapsed_ms(started),
                running_files: names,
            };

            let _ = app.emit(EVENT_PROGRESS, payload);
        })
    };

    report_progress(true);

    pool.install(|| {
        files.par_iter().for_each(|file| {
            if cancel.load(Ordering::Relaxed) {
                return;
            }

            {
                let mut guard = lock_unpoisoned(&running_files);
                guard.push((file.path.clone(), file.name.clone()));
            }

            let _ = app.emit(
                EVENT_FILE_START,
                FileStartPayload {
                    task_id: task_id.clone(),
                    path: file.path.clone(),
                    name: file.name.clone(),
                    size: file.size,
                },
            );
            report_progress(true);

            let file_started = Instant::now();
            let path: PathBuf = open_path(&file.path, Some(&file.fs_path));
            let processed_for_file = Arc::clone(&processed_bytes);
            let report_for_file = Arc::clone(&report_progress);

            let outcome = hash_file(&path, buffer_size, &cancel, move |delta| {
                processed_for_file.fetch_add(delta, Ordering::Relaxed);
                report_for_file(false);
            });

            {
                let mut guard = lock_unpoisoned(&running_files);
                guard.retain(|(path, _)| path != &file.path);
            }

            let finished_at = Local::now().to_rfc3339_opts(SecondsFormat::Secs, false);

            match outcome {
                Ok(result) => {
                    completed.fetch_add(1, Ordering::Relaxed);
                    let _ = app.emit(
                        EVENT_FILE_RESULT,
                        FileResultPayload {
                            task_id: task_id.clone(),
                            path: file.path.clone(),
                            md5: Some(result.md5),
                            sha256: Some(result.sha256),
                            size: file.size,
                            duration_ms: elapsed_ms(file_started),
                            finished_at,
                            error: None,
                        },
                    );
                }
                Err(HashError::Cancelled) => {
                    // 用户主动停止，不将文件标记为失败；由 finished 事件恢复等待状态。
                }
                Err(error) => {
                    completed.fetch_add(1, Ordering::Relaxed);
                    failed.fetch_add(1, Ordering::Relaxed);
                    let _ = app.emit(
                        EVENT_FILE_RESULT,
                        FileResultPayload {
                            task_id: task_id.clone(),
                            path: file.path.clone(),
                            md5: None,
                            sha256: None,
                            size: file.size,
                            duration_ms: elapsed_ms(file_started),
                            finished_at,
                            error: Some(error.to_string()),
                        },
                    );
                }
            }

            report_progress(true);
        });
    });

    let completed_count = completed.load(Ordering::Relaxed);
    let failed_count = failed.load(Ordering::Relaxed);
    let cancelled = cancel.load(Ordering::Relaxed) && completed_count < total;

    emit_finished(
        &app,
        FinishedPayload {
            task_id,
            cancelled,
            total,
            completed: completed_count,
            failed: failed_count,
            elapsed_ms: elapsed_ms(started),
            error: None,
        },
    );
}

fn emit_finished(app: &AppHandle, payload: FinishedPayload) {
    let _ = app.emit(EVENT_FINISHED, payload);
}

pub fn cpu_cores() -> usize {
    thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
}

pub fn default_concurrency() -> usize {
    cpu_cores().clamp(1, 8)
}

fn elapsed_ms(started: Instant) -> u64 {
    let millis = started.elapsed().as_millis();
    u64::try_from(millis).unwrap_or(u64::MAX)
}

fn epoch_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
