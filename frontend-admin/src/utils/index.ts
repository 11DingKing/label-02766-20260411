import { ElMessageBox } from 'element-plus'

/** Format date string to localized display */
export function formatDate(dateStr: string | null | undefined): string {
  if (!dateStr) return '-'
  const d = new Date(dateStr)
  return d.toLocaleString('zh-CN', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  })
}

/** Format duration in milliseconds to human readable */
export function formatDuration(ms: number | null | undefined): string {
  if (ms === null || ms === undefined) return '-'
  if (ms < 1000) return `${ms}ms`
  if (ms < 60000) return `${(ms / 1000).toFixed(1)}s`
  return `${Math.floor(ms / 60000)}m ${Math.round((ms % 60000) / 1000)}s`
}

/** Get status tag type for Element Plus */
export function getStatusType(status: string): string {
  const map: Record<string, string> = {
    idle: 'info',
    running: 'warning',
    completed: 'success',
    failed: 'danger',
    cancelled: 'info',
    pending: 'info',
  }
  return map[status] || 'info'
}

/** Get status display text */
export function getStatusLabel(status: string): string {
  const map: Record<string, string> = {
    idle: '空闲',
    running: '运行中',
    completed: '已完成',
    failed: '失败',
    cancelled: '已取消',
    pending: '等待中',
    manual: '手动',
    one_time: '一次性',
    recurring: '循环',
  }
  return map[status] || status
}

/** Confirm dialog wrapper */
export function confirmAction(message: string, title = '确认操作'): Promise<boolean> {
  return ElMessageBox.confirm(message, title, {
    confirmButtonText: '确认',
    cancelButtonText: '取消',
    type: 'warning',
  })
    .then(() => true)
    .catch(() => false)
}

/** Get trigger type display text */
export function getTriggerLabel(trigger: string): string {
  const map: Record<string, string> = {
    manual: '手动触发',
    scheduled: '定时调度',
    dependency: '依赖触发',
  }
  return map[trigger] || trigger
}
