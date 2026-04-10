import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import {
  scriptApi,
  type ScriptItem,
  type ScriptVersionItem,
  type CreateScriptParams,
  type UpdateScriptParams,
  type TestScriptResult,
} from '@/api/script'

export const useScriptStore = defineStore('script', () => {
  const scripts = ref<ScriptItem[]>([])
  const currentScript = ref<ScriptItem | null>(null)
  const versions = ref<ScriptVersionItem[]>([])
  const total = ref(0)
  const loading = ref(false)
  const page = ref(1)
  const pageSize = ref(20)

  const activeScripts = computed(() => scripts.value.filter(s => s.is_active))

  async function fetchScripts(params?: { page?: number; page_size?: number; keyword?: string }) {
    loading.value = true
    try {
      const res = await scriptApi.list(params)
      scripts.value = res.data.items
      total.value = res.data.total
      page.value = res.data.page
      pageSize.value = res.data.page_size
    } finally {
      loading.value = false
    }
  }

  async function fetchScript(id: string) {
    loading.value = true
    try {
      const res = await scriptApi.get(id)
      currentScript.value = res.data
      return res.data
    } finally {
      loading.value = false
    }
  }

  async function createScript(params: CreateScriptParams) {
    const res = await scriptApi.create(params)
    scripts.value.unshift(res.data)
    total.value++
    return res.data
  }

  async function updateScript(id: string, params: UpdateScriptParams) {
    const res = await scriptApi.update(id, params)
    const idx = scripts.value.findIndex(s => s.id === id)
    if (idx !== -1) scripts.value[idx] = res.data
    if (currentScript.value?.id === id) currentScript.value = res.data
    return res.data
  }

  async function deleteScript(id: string) {
    await scriptApi.delete(id)
    scripts.value = scripts.value.filter(s => s.id !== id)
    total.value--
    if (currentScript.value?.id === id) currentScript.value = null
  }

  async function testScript(id: string, params?: { content?: string; parameters?: Record<string, any> }): Promise<TestScriptResult> {
    const res = await scriptApi.test(id, params)
    return res.data
  }

  async function fetchVersions(id: string) {
    const res = await scriptApi.getVersions(id)
    versions.value = res.data
    return res.data
  }

  async function rollbackVersion(id: string, version: number) {
    const res = await scriptApi.rollback(id, version)
    if (currentScript.value?.id === id) currentScript.value = res.data
    return res.data
  }

  function clearCurrent() {
    currentScript.value = null
    versions.value = []
  }

  return {
    scripts, currentScript, versions, total, loading, page, pageSize,
    activeScripts,
    fetchScripts, fetchScript, createScript, updateScript, deleteScript,
    testScript, fetchVersions, rollbackVersion, clearCurrent,
  }
})
