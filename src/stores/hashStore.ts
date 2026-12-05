import { computed, ref, watch } from 'vue'
import { defineStore } from 'pinia'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog'

import { useToast } from '@/composables/useToast'
import type {
  ExportEntry,
  ExportFormat,
  ExportReceipt,
  FileResultPayload,
  FileStartPayload,
  FilterMode,
  HashFileInput,
  HashFileItem,
  HashFinishedPayload,
  HashProgressPayload,
  ReferenceKind,
  RuntimeInfo,
  ScanResult,
  ScannedFile,
  SortDirection,
  SortKey,
  ThemeMode,
} from '@/types'
import { copyText } from '@/utils/clipboard'
import { basename, errorMessage, exportTimestamp, parseReference } from '@/utils/format'

const THEME_KEY = 'zhiyan-hash:theme'
const SETTINGS_KEY = 'zhiyan-hash:settings'
const DEFAULT_BUFFER_SIZE = 8192

const CONCURRENCY_OPTIONS = [1, 2, 4, 6, 8, 12, 16] as const
const BUFFER_OPTIONS = [8192, 16384, 65536, 262144, 1048576] as const

type RunState = 'idle' | 'running' | 'completed' | 'cancelled' | 'failed'

interface PersistedSettings {
  concurrencyMode?: number
  bufferSize?: number
}

function normalizePathKey(path: string): string {
  const isWindowsPath = /^[a-zA-Z]:[\\/]/.test(path) || path.startsWith('\\\\')
  const normalized = path.replace(/\\/g, '/')
  return isWindowsPath ? normalized.toLowerCase() : normalized
}

function createTaskId(): string {
  if (typeof crypto !== 'undefined' && 'randomUUID' in crypto) {
    return crypto.randomUUID()
  }
  return `task-${Date.now()}-${Math.random().toString(16).slice(2)}`
}

function readTheme(): ThemeMode {
  const saved = localStorage.getItem(THEME_KEY)
  if (saved === 'light' || saved === 'dark') {
    return saved
  }
  return window.matchMedia?.('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
}

function readSettings(): PersistedSettings {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY)
    if (!raw) {
      return {}
    }
    return JSON.parse(raw) as PersistedSettings
  } catch {
    return {}
  }
}

export const useHashStore = defineStore('hash', () => {
  const toast = useToast()

  /* --------------------------------- State -------------------------------- */

  const files = ref<HashFileItem[]>([])
  const scanning = ref(false)
  const running = ref(false)
  const stopping = ref(false)
  const runState = ref<RunState>('idle')
  const taskId = ref<string | null>(null)

  const activeFiles = ref<string[]>([])
  const processedBytes = ref(0)
  const totalBytes = ref(0)
  const elapsedMs = ref(0)

  const referenceInput = ref('')
  const filter = ref<FilterMode>('all')
  const sortKey = ref<SortKey>('seq')
  const sortDirection = ref<SortDirection>('asc')

  const settings = readSettings()
  const concurrencyMode = ref(
    CONCURRENCY_OPTIONS.includes((settings.concurrencyMode ?? 0) as (typeof CONCURRENCY_OPTIONS)[number]) ? settings.concurrencyMode ?? 0 : 0,
  )
  const bufferSize = ref(
    BUFFER_OPTIONS.includes((settings.bufferSize ?? DEFAULT_BUFFER_SIZE) as (typeof BUFFER_OPTIONS)[number])
      ? settings.bufferSize ?? DEFAULT_BUFFER_SIZE
      : DEFAULT_BUFFER_SIZE,
  )
  const theme = ref<ThemeMode>(readTheme())

  const runtimeInfo = ref<RuntimeInfo>({
    cpuCores: navigator.hardwareConcurrency || 4,
    defaultConcurrency: Math.max(1, Math.min(navigator.hardwareConcurrency || 4, 8)),
    defaultBufferSize: DEFAULT_BUFFER_SIZE,
  })

  /** 事件回调按路径查找行，避免每次扫描整个列表 */
  const rowByKey = new Map<string, HashFileItem>()
  const unlisteners: UnlistenFn[] = []
  let initialized = false

  /* ------------------------------- Computeds ------------------------------- */

  const totalCount = computed(() => files.value.length)
  const completedCount = computed(() => files.value.filter(file => file.status === 'success' || file.status === 'error').length)
  const failedCount = computed(() => files.value.filter(file => file.status === 'error').length)
  const processingCount = computed(() => files.value.filter(file => file.status === 'processing').length)
  const totalSize = computed(() => files.value.reduce((sum, file) => sum + (file.size || 0), 0))

  const effectiveConcurrency = computed(() => (concurrencyMode.value > 0 ? concurrencyMode.value : runtimeInfo.value.defaultConcurrency))

  const reference = computed(() => parseReference(referenceInput.value))
  const referenceActive = computed(() => reference.value.kind === 'md5' || reference.value.kind === 'sha256')
  const referenceKind = computed<ReferenceKind>(() => reference.value.kind)

  const speed = computed(() => {
    if (!running.value || elapsedMs.value <= 0) {
      return 0
    }
    return (processedBytes.value / elapsedMs.value) * 1000
  })

  const progressPercent = computed(() => {
    if (totalCount.value === 0) {
      return 0
    }

    if (running.value) {
      if (totalBytes.value > 0 && processedBytes.value > 0) {
        // 留 0.5% 给最终事件，避免进度条在任务收尾前长时间停在 100%。
        return Math.min(99.5, (processedBytes.value / totalBytes.value) * 100)
      }
      return Math.min(99, (completedCount.value / totalCount.value) * 100)
    }

    if (completedCount.value === totalCount.value) {
      return 100
    }
    return (completedCount.value / totalCount.value) * 100
  })

  function matchOf(file: HashFileItem): boolean | null {
    if (!referenceActive.value || file.status !== 'success') {
      return null
    }
    const hash = reference.value.kind === 'md5' ? file.md5 : file.sha256
    if (!hash) {
      return null
    }
    return hash.toLowerCase() === reference.value.value
  }

  const mismatchCount = computed(() => files.value.filter(file => matchOf(file) === false).length)
  const matchedCount = computed(() => files.value.filter(file => matchOf(file) === true).length)

  const matchSummary = computed(() => {
    if (reference.value.kind === 'invalid') {
      return '参考哈希格式不正确'
    }
    if (!referenceActive.value) {
      return '粘贴参考哈希后自动比对'
    }
    if (completedCount.value === 0) {
      return '等待校验结果'
    }
    if (mismatchCount.value === 0 && matchedCount.value > 0) {
      return '全部匹配'
    }
    if (mismatchCount.value > 0) {
      return `${mismatchCount.value} 个文件不匹配`
    }
    return '暂无可比对的结果'
  })

  const filterCounts = computed(() => ({
    all: totalCount.value,
    success: files.value.filter(file => file.status === 'success').length,
    error: failedCount.value,
    mismatch: mismatchCount.value,
  }))

  const filteredFiles = computed(() => {
    let list = files.value

    if (filter.value === 'success') {
      list = list.filter(file => file.status === 'success')
    } else if (filter.value === 'error') {
      list = list.filter(file => file.status === 'error')
    } else if (filter.value === 'mismatch') {
      list = list.filter(file => matchOf(file) === false)
    }

    const direction = sortDirection.value === 'asc' ? 1 : -1
    const collator = new Intl.Collator('zh-CN', {
      numeric: true,
      sensitivity: 'base',
    })

    return [...list].sort((a, b) => {
      let result = 0
      if (sortKey.value === 'name') {
        result = collator.compare(a.name, b.name)
      } else if (sortKey.value === 'size') {
        result = a.size - b.size
      } else {
        result = a.seq - b.seq
      }
      return result * direction
    })
  })

  /** 顶部状态文案 */
  const phase = computed<'empty' | 'scanning' | 'running' | 'stopping' | 'completed' | 'cancelled' | 'failed'>(() => {
    if (scanning.value) return 'scanning'
    if (stopping.value) return 'stopping'
    if (running.value) return 'running'
    if (files.value.length === 0) return 'empty'
    if (runState.value === 'cancelled') return 'cancelled'
    if (failedCount.value > 0) return 'failed'
    if (completedCount.value === totalCount.value) return 'completed'
    return 'empty'
  })

  /* ------------------------------- Utilities ------------------------------- */

  function applyTheme(value: ThemeMode): void {
    document.documentElement.dataset.theme = value
    document.documentElement.style.colorScheme = value

    // 同步原生窗口标题栏，避免深色界面顶部出现亮色系统边框。
    if (isTauri()) {
      void getCurrentWindow()
        .setTheme(value)
        .catch(() => undefined)
    }
  }

  function setTheme(value: ThemeMode): void {
    theme.value = value
  }

  function toggleTheme(): void {
    theme.value = theme.value === 'light' ? 'dark' : 'light'
  }

  function setFilter(value: FilterMode): void {
    filter.value = value
  }

  function setSort(key: SortKey): void {
    if (key === 'seq') {
      sortKey.value = 'seq'
      sortDirection.value = 'asc'
      return
    }
    if (sortKey.value === key) {
      sortDirection.value = sortDirection.value === 'asc' ? 'desc' : 'asc'
    } else {
      sortKey.value = key
      sortDirection.value = 'asc'
    }
  }

  function resequence(): void {
    files.value.forEach((file, index) => {
      file.seq = index + 1
    })
  }

  function addItem(scanned: ScannedFile, seq: number): void {
    const id = normalizePathKey(scanned.path)
    const item: HashFileItem = {
      id,
      seq,
      path: scanned.path,
      fsPath: scanned.fsPath,
      name: scanned.name || basename(scanned.path),
      size: scanned.size,
      md5: '',
      sha256: '',
      status: 'pending',
      error: '',
      durationMs: 0,
      checkedAt: '',
    }
    files.value.push(item)
    const proxy = files.value[files.value.length - 1]
    if (proxy) {
      rowByKey.set(id, proxy)
    }
  }

  function resetRows(): void {
    files.value.forEach(file => {
      file.md5 = ''
      file.sha256 = ''
      file.status = 'pending'
      file.error = ''
      file.durationMs = 0
      file.checkedAt = ''
    })
  }

  /* ----------------------------- File scanning ----------------------------- */

  async function addPaths(paths: string[]): Promise<void> {
    if (running.value) {
      toast.warning('校验进行中，请等待任务结束或先停止')
      return
    }
    if (scanning.value) {
      toast.info('正在扫描文件，请稍候')
      return
    }
    if (paths.length === 0) {
      return
    }

    scanning.value = true
    try {
      const result = await invoke<ScanResult>('scan_paths', { paths })
      let added = 0
      let duplicates = 0
      let nextSeq = files.value.reduce((max, file) => Math.max(max, file.seq), 0) + 1

      for (const file of result.files) {
        const key = normalizePathKey(file.path)
        if (rowByKey.has(key)) {
          duplicates += 1
          continue
        }
        addItem(file, nextSeq)
        nextSeq += 1
        added += 1
      }

      resequence()

      if (added > 0) {
        if (runState.value !== 'running') {
          runState.value = 'idle'
        }
        toast.success(`已添加 ${added} 个文件`)
      } else if (duplicates > 0 && result.skipped.length === 0) {
        toast.info('所选文件均已在列表中')
      } else if (result.skipped.length === 0) {
        toast.info('未找到可校验的常规文件')
      }

      if (result.skipped.length > 0) {
        toast.warning(`已跳过 ${result.skipped.length} 个不可读取项`)
      }
    } catch (error) {
      toast.error(`扫描失败：${errorMessage(error)}`)
    } finally {
      scanning.value = false
    }
  }

  async function pickFiles(): Promise<void> {
    if (running.value || scanning.value) {
      return
    }
    try {
      const selection = await openDialog({
        title: '选择要校验的文件',
        multiple: true,
        directory: false,
      })
      if (!selection) {
        return
      }
      await addPaths(Array.isArray(selection) ? selection : [selection])
    } catch (error) {
      toast.error(`打开文件选择器失败：${errorMessage(error)}`)
    }
  }

  async function pickFolder(): Promise<void> {
    if (running.value || scanning.value) {
      return
    }
    try {
      const selection = await openDialog({
        title: '选择要递归校验的文件夹',
        multiple: false,
        directory: true,
      })
      if (!selection) {
        return
      }
      await addPaths([selection])
    } catch (error) {
      toast.error(`打开文件夹选择器失败：${errorMessage(error)}`)
    }
  }

  function removeFile(id: string): void {
    if (running.value || scanning.value) {
      return
    }
    const index = files.value.findIndex(file => file.id === id)
    if (index < 0) {
      return
    }
    files.value.splice(index, 1)
    rowByKey.delete(id)
    resequence()
    if (files.value.length === 0) {
      runState.value = 'idle'
      processedBytes.value = 0
      totalBytes.value = 0
      elapsedMs.value = 0
    }
  }

  function clearFiles(): void {
    if (running.value || scanning.value) {
      toast.warning('校验进行中，无法清空列表')
      return
    }
    files.value = []
    rowByKey.clear()
    activeFiles.value = []
    processedBytes.value = 0
    totalBytes.value = 0
    elapsedMs.value = 0
    runState.value = 'idle'
    taskId.value = null
    filter.value = 'all'
  }

  /* ------------------------------ Hash actions ----------------------------- */

  async function startHashing(): Promise<void> {
    if (running.value) {
      return
    }
    if (scanning.value) {
      toast.info('正在扫描文件，请稍候')
      return
    }
    if (files.value.length === 0) {
      toast.warning('请先添加需要校验的文件')
      return
    }

    const id = createTaskId()
    taskId.value = id
    resetRows()
    activeFiles.value = []
    processedBytes.value = 0
    totalBytes.value = totalSize.value
    elapsedMs.value = 0
    stopping.value = false
    running.value = true
    runState.value = 'running'

    const payload: HashFileInput[] = files.value.map(file => ({
      path: file.path,
      fsPath: file.fsPath,
      name: file.name,
      size: file.size,
    }))

    try {
      await invoke<string>('start_hashing', {
        taskId: id,
        files: payload,
        options: {
          concurrency: concurrencyMode.value > 0 ? concurrencyMode.value : null,
          bufferSize: bufferSize.value,
        },
      })
    } catch (error) {
      if (taskId.value === id) {
        running.value = false
        stopping.value = false
        activeFiles.value = []
        runState.value = 'failed'
        files.value.forEach(file => {
          if (file.status === 'processing' || file.status === 'pending') {
            file.status = 'pending'
          }
        })
      }
      toast.error(`启动校验失败：${errorMessage(error)}`)
    }
  }

  async function stopHashing(): Promise<void> {
    if (!running.value || stopping.value) {
      return
    }
    stopping.value = true
    try {
      const accepted = await invoke<boolean>('cancel_hashing')
      if (!accepted) {
        stopping.value = false
      }
    } catch (error) {
      stopping.value = false
      toast.error(`停止任务失败：${errorMessage(error)}`)
    }
  }

  async function copyHash(value: string, label: string): Promise<boolean> {
    if (!value) {
      toast.warning('该文件尚未生成哈希值')
      return false
    }
    const success = await copyText(value)
    if (success) {
      toast.success(`${label} 已复制`)
    } else {
      toast.error('复制失败，请检查剪贴板权限')
    }
    return success
  }

  /* -------------------------------- Events -------------------------------- */

  function handleFileStart(payload: FileStartPayload): void {
    if (payload.taskId !== taskId.value) {
      return
    }
    const item = rowByKey.get(normalizePathKey(payload.path))
    if (!item) {
      return
    }
    item.status = 'processing'
    item.error = ''
    if (!activeFiles.value.includes(payload.name)) {
      activeFiles.value = [...activeFiles.value, payload.name]
    }
  }

  function handleFileResult(payload: FileResultPayload): void {
    if (payload.taskId !== taskId.value) {
      return
    }
    const item = rowByKey.get(normalizePathKey(payload.path))
    if (!item) {
      return
    }

    item.durationMs = payload.durationMs
    item.checkedAt = payload.finishedAt
    if (payload.error) {
      item.status = 'error'
      item.error = payload.error
      item.md5 = ''
      item.sha256 = ''
    } else {
      item.status = 'success'
      item.error = ''
      item.md5 = payload.md5 ?? ''
      item.sha256 = payload.sha256 ?? ''
    }
  }

  function handleProgress(payload: HashProgressPayload): void {
    if (payload.taskId !== taskId.value) {
      return
    }
    processedBytes.value = payload.processedBytes
    totalBytes.value = payload.totalBytes
    elapsedMs.value = payload.elapsedMs
    activeFiles.value = payload.runningFiles
  }

  function handleFinished(payload: HashFinishedPayload): void {
    if (payload.taskId !== taskId.value) {
      return
    }

    running.value = false
    stopping.value = false
    activeFiles.value = []
    elapsedMs.value = payload.elapsedMs

    if (payload.error) {
      runState.value = 'failed'
      files.value.forEach(file => {
        if (file.status !== 'success') {
          file.status = 'error'
          file.error = file.error || payload.error || '任务执行失败'
        }
      })
      toast.error(`校验任务异常：${payload.error}`)
      return
    }

    if (payload.cancelled) {
      runState.value = 'cancelled'
      files.value.forEach(file => {
        if (file.status === 'processing') {
          file.status = 'pending'
          file.md5 = ''
          file.sha256 = ''
          file.checkedAt = ''
        }
      })
      toast.warning('已停止校验任务')
      return
    }

    runState.value = failedCount.value > 0 ? 'failed' : 'completed'
    if (failedCount.value > 0) {
      toast.warning(`校验完成，共 ${payload.total} 个文件，${payload.failed} 个失败`)
    } else {
      toast.success(`校验完成，共 ${payload.completed} 个文件`)
    }
  }

  async function bindEvents(): Promise<void> {
    if (!isTauri()) {
      return
    }
    try {
      unlisteners.push(
        await listen<FileStartPayload>('hash-file-start', event => handleFileStart(event.payload)),
        await listen<FileResultPayload>('hash-file-result', event => handleFileResult(event.payload)),
        await listen<HashProgressPayload>('hash-progress', event => handleProgress(event.payload)),
        await listen<HashFinishedPayload>('hash-finished', event => handleFinished(event.payload)),
      )
    } catch (error) {
      toast.error(`初始化进度监听失败：${errorMessage(error)}`)
    }
  }

  async function initialize(): Promise<void> {
    if (initialized) {
      return
    }
    initialized = true

    await bindEvents()

    if (isTauri()) {
      try {
        runtimeInfo.value = await invoke<RuntimeInfo>('get_runtime_info')
      } catch {
        // 使用 navigator.hardwareConcurrency 的保守回退值。
      }
    }
  }

  /* -------------------------------- Exporting ------------------------------- */

  async function exportManifest(format: ExportFormat, filteredOnly: boolean): Promise<boolean> {
    if (running.value || scanning.value) {
      toast.warning('请等待当前任务结束后再导出')
      return false
    }

    const source = filteredOnly ? filteredFiles.value : files.value
    if (source.length === 0) {
      toast.warning('当前没有可导出的结果')
      return false
    }

    const extension = format === 'csv' ? 'csv' : 'txt'
    const formatLabel = format === 'csv' ? 'CSV 表格' : 'TXT 文本'

    try {
      const path = await saveDialog({
        title: `导出${formatLabel}校验清单`,
        defaultPath: `hash-manifest-${exportTimestamp()}.${extension}`,
        filters: [
          {
            name: formatLabel,
            extensions: [extension],
          },
        ],
      })

      if (!path) {
        return false
      }

      const entries: ExportEntry[] = source.map(file => ({
        path: file.path,
        size: file.size,
        md5: file.md5,
        sha256: file.sha256,
        checkedAt: file.checkedAt || '未校验',
      }))

      const receipt = await invoke<ExportReceipt>('export_manifest', {
        request: {
          path,
          format,
          entries,
        },
      })

      toast.success(`已导出 ${receipt.count} 条校验结果`)
      return true
    } catch (error) {
      toast.error(`导出失败：${errorMessage(error)}`)
      return false
    }
  }

  /* --------------------------------- Watchers -------------------------------- */

  watch(
    theme,
    value => {
      applyTheme(value)
      localStorage.setItem(THEME_KEY, value)
    },
    { immediate: true },
  )

  watch(
    [concurrencyMode, bufferSize],
    ([concurrency, buffer]) => {
      localStorage.setItem(SETTINGS_KEY, JSON.stringify({ concurrencyMode: concurrency, bufferSize: buffer }))
    },
    { deep: false },
  )

  watch(
    () => reference.value.kind,
    kind => {
      if (kind !== 'md5' && kind !== 'sha256' && filter.value === 'mismatch') {
        filter.value = 'all'
      }
    },
  )

  // 初始化时确保持久化的主题立即生效。
  applyTheme(theme.value)

  return {
    // state
    files,
    scanning,
    running,
    stopping,
    runState,
    taskId,
    activeFiles,
    processedBytes,
    totalBytes,
    elapsedMs,
    referenceInput,
    filter,
    sortKey,
    sortDirection,
    concurrencyMode,
    bufferSize,
    theme,
    runtimeInfo,

    // computeds
    totalCount,
    completedCount,
    failedCount,
    processingCount,
    totalSize,
    effectiveConcurrency,
    reference,
    referenceActive,
    referenceKind,
    speed,
    progressPercent,
    mismatchCount,
    matchedCount,
    matchSummary,
    filterCounts,
    filteredFiles,
    phase,

    // options
    concurrencyOptions: CONCURRENCY_OPTIONS,
    bufferOptions: BUFFER_OPTIONS,

    // actions
    toggleTheme,
    setTheme,
    setFilter,
    setSort,
    addPaths,
    pickFiles,
    pickFolder,
    removeFile,
    clearFiles,
    startHashing,
    stopHashing,
    copyHash,
    exportManifest,
    initialize,
    matchOf,
  }
})
