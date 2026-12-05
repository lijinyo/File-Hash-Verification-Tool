/**
 * 前后端共享的数据结构。
 *
 * Rust 侧结构体统一使用 `#[serde(rename_all = "camelCase")]`，
 * 因此事件 payload 与命令参数均以 camelCase 传递。
 */

export type HashStatus = 'pending' | 'processing' | 'success' | 'error'

export type FilterMode = 'all' | 'success' | 'error' | 'mismatch'

export type SortKey = 'seq' | 'name' | 'size'

export type SortDirection = 'asc' | 'desc'

export type ThemeMode = 'light' | 'dark'

export type ToastKind = 'success' | 'error' | 'warning' | 'info'

export type ReferenceKind = 'empty' | 'md5' | 'sha256' | 'invalid'

export type ExportFormat = 'txt' | 'csv'

/** 后端扫描后的文件信息 */
export interface ScannedFile {
  /** 用于界面展示与导出的可读路径 */
  path: string
  /** 规范化后的真实路径，用于兼容 Windows 超长路径 */
  fsPath: string
  name: string
  size: number
}

export interface SkippedFile {
  path: string
  reason: string
}

export interface ScanResult {
  files: ScannedFile[]
  skipped: SkippedFile[]
}

/** 前端结果表格行 */
export interface HashFileItem extends ScannedFile {
  id: string
  seq: number
  md5: string
  sha256: string
  status: HashStatus
  error: string
  durationMs: number
  checkedAt: string
}

export interface RuntimeInfo {
  cpuCores: number
  defaultConcurrency: number
  defaultBufferSize: number
}

export interface HashOptions {
  concurrency: number | null
  bufferSize: number
}

export interface HashFileInput {
  path: string
  fsPath: string
  name: string
  size: number
}

/* ------------------------------ Tauri events ------------------------------ */

export interface FileStartPayload {
  taskId: string
  path: string
  name: string
  size: number
}

export interface FileResultPayload {
  taskId: string
  path: string
  md5: string | null
  sha256: string | null
  size: number
  durationMs: number
  finishedAt: string
  error: string | null
}

export interface HashProgressPayload {
  taskId: string
  total: number
  completed: number
  failed: number
  processedBytes: number
  totalBytes: number
  elapsedMs: number
  runningFiles: string[]
}

export interface HashFinishedPayload {
  taskId: string
  cancelled: boolean
  total: number
  completed: number
  failed: number
  elapsedMs: number
  error: string | null
}

/* -------------------------------- Exporting ------------------------------- */

export interface ExportEntry {
  path: string
  size: number
  md5: string
  sha256: string
  checkedAt: string
}

export interface ExportReceipt {
  path: string
  count: number
  bytes: number
}

/* ------------------------------ Toast message ----------------------------- */

export interface ToastItem {
  id: number
  kind: ToastKind
  message: string
}

export interface ParsedReference {
  kind: ReferenceKind
  value: string
}
