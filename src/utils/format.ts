const BYTE_UNITS = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'] as const

/** 将字节数格式化为适合界面展示的字符串，1024 进制。 */
export function formatBytes(bytes: number, decimals?: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return '0 B'
  }

  const exponent = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), BYTE_UNITS.length - 1)
  const value = bytes / 1024 ** exponent
  const precision = decimals ?? (exponent === 0 ? 0 : value >= 100 ? 0 : value >= 10 ? 1 : 2)

  return `${value
    .toFixed(precision)
    .replace(/\.0+$/, '')
    .replace(/(\.\d*[1-9])0+$/, '$1')} ${BYTE_UNITS[exponent]}`
}

export function formatSpeed(bytesPerSecond: number): string {
  if (!Number.isFinite(bytesPerSecond) || bytesPerSecond <= 0) {
    return '—'
  }
  return `${formatBytes(bytesPerSecond, 1)}/s`
}

export function formatPercent(value: number): string {
  if (!Number.isFinite(value) || value <= 0) {
    return '0%'
  }
  const clamped = Math.min(100, value)
  return `${clamped.toFixed(clamped >= 99.95 ? 0 : 1).replace(/\.0$/, '')}%`
}

export function formatElapsed(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) {
    return '0.0 s'
  }
  if (ms < 1000) {
    return `${Math.round(ms)} ms`
  }
  const seconds = ms / 1000
  if (seconds < 60) {
    return `${seconds.toFixed(1)} s`
  }
  const minutes = Math.floor(seconds / 60)
  const rest = Math.round(seconds % 60)
  return `${minutes} 分 ${rest} 秒`
}

/** 导出文件默认名称：hash-manifest-20261205-104500 */
export function exportTimestamp(date = new Date()): string {
  const pad = (value: number) => String(value).padStart(2, '0')
  return (
    [date.getFullYear(), pad(date.getMonth() + 1), pad(date.getDate())].join('') +
    '-' +
    [pad(date.getHours()), pad(date.getMinutes()), pad(date.getSeconds())].join('')
  )
}

export function basename(path: string): string {
  const normalized = path.replace(/[/\\]+$/, '')
  const segments = normalized.split(/[/\\]/)
  return segments[segments.length - 1] || normalized
}

export function errorMessage(error: unknown): string {
  if (typeof error === 'string') {
    return error
  }
  if (error instanceof Error) {
    return error.message
  }
  try {
    return JSON.stringify(error)
  } catch {
    return '未知错误'
  }
}

export function isHexHash(value: string, length: 32 | 64): boolean {
  return new RegExp(`^[a-fA-F0-9]{${length}}$`).test(value.trim())
}

/**
 * 支持直接粘贴哈希，或使用 “MD5: xxx / SHA256=xxx” 形式。
 * 多余空白会被自动忽略，大小写不敏感。
 */
export function parseReference(raw: string): {
  kind: 'empty' | 'md5' | 'sha256' | 'invalid'
  value: string
} {
  const compact = raw.trim().replace(/\s+/g, '').toLowerCase()
  if (!compact) {
    return { kind: 'empty', value: '' }
  }

  const stripped = compact.replace(/^(md5|sha-?256)[:=]/i, '')

  if (isHexHash(stripped, 32)) {
    return { kind: 'md5', value: stripped.toLowerCase() }
  }
  if (isHexHash(stripped, 64)) {
    return { kind: 'sha256', value: stripped.toLowerCase() }
  }
  return { kind: 'invalid', value: stripped }
}
