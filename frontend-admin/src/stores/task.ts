import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { taskApi, type TaskItem, type CreateTaskParams, type UpdateTaskParams } from '@/api/task'

export const useTaskStore = defineStore('task', () => {
  const tasks = ref<TaskItem[]>([])
  const currentTask = ref<TaskItem | null>(null)
  const total = ref(0)
  const loading = ref(false)
  const page = ref(1)
  const pageSize = ref(20)

  const activeTasks = computed(() => tasks.value.filter(t => t.is_active))
  const runningTasks = computed(() => tasks.value.filter(t => t.status === 'running'))

  async function fetchTasks(params?: { page?: number; page_size?: number; keyword?: string; status?: string }) {
    loading.value = true
    try {
      const res = await taskApi.list(params)
      tasks.value = res.data.items
      total.value = res.data.total
      page.value = res.data.page
      pageSize.value = res.data.page_size
    } finally {
      loading.value = false
    }
  }

  async function fetchTask(id: string) {
    loading.value = true
    try {
      const res = await taskApi.get(id)
      currentTask.value = res.data
      return res.data
    } finally {
      loading.value = false
    }
  }

  async function createTask(params: CreateTaskParams) {
    const res = await taskApi.create(params)
    tasks.value.unshift(res.data)
    total.value++
    return res.data
  }

  async function updateTask(id: string, params: UpdateTaskParams) {
    const res = await taskApi.update(id, params)
    const idx = tasks.value.findIndex(t => t.id === id)
    if (idx !== -1) tasks.value[idx] = res.data
    if (currentTask.value?.id === id) currentTask.value = res.data
    return res.data
  }

  async function deleteTask(id: string) {
    await taskApi.delete(id)
    tasks.value = tasks.value.filter(t => t.id !== id)
    total.value--
    if (currentTask.value?.id === id) currentTask.value = null
  }

  async function executeTask(id: string, parameters?: Record<string, any>) {
    const res = await taskApi.execute(id, parameters ? { parameters } : undefined)
    return res.data
  }

  function clearCurrent() {
    currentTask.value = null
  }

  return {
    tasks, currentTask, total, loading, page, pageSize,
    activeTasks, runningTasks,
    fetchTasks, fetchTask, createTask, updateTask, deleteTask, executeTask, clearCurrent,
  }
})
