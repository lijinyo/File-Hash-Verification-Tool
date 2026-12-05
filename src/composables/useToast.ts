import { ref } from 'vue'
import type { ToastItem, ToastKind } from '@/types'

const MAX_TOASTS = 4
const DEFAULT_DURATION = 3000

const toasts = ref<ToastItem[]>([])
const timers = new Map<number, number>()
let seed = 0

function dismiss(id: number): void {
  toasts.value = toasts.value.filter(toast => toast.id !== id)
  const timer = timers.get(id)
  if (timer !== undefined) {
    window.clearTimeout(timer)
    timers.delete(id)
  }
}

function push(message: string, kind: ToastKind = 'info', duration = DEFAULT_DURATION): number {
  const id = ++seed
  const toast: ToastItem = { id, kind, message }

  toasts.value.push(toast)
  if (toasts.value.length > MAX_TOASTS) {
    dismiss(toasts.value[0].id)
  }

  const timer = window.setTimeout(() => dismiss(id), duration)
  timers.set(id, timer)
  return id
}

export function useToast() {
  return {
    toasts,
    dismiss,
    push,
    success: (message: string) => push(message, 'success'),
    error: (message: string) => push(message, 'error', 4500),
    warning: (message: string) => push(message, 'warning', 3800),
    info: (message: string) => push(message, 'info'),
  }
}
