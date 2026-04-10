<template>
  <div class="script-editor-page" v-loading="loading">
    <div class="page-header animate-fade-in-up">
      <div>
        <el-breadcrumb>
          <el-breadcrumb-item :to="{ path: '/scripts' }">脚本管理</el-breadcrumb-item>
          <el-breadcrumb-item>{{ script?.name }}</el-breadcrumb-item>
        </el-breadcrumb>
        <div class="title-row">
          <h1 class="page-title">{{ script?.name }}</h1>
          <el-tag size="small" effect="plain">v{{ script?.version }}</el-tag>
        </div>
      </div>
      <div class="header-actions">
        <el-button @click="handleTest" :loading="testing" type="success">
          <el-icon><VideoPlay /></el-icon>测试运行
        </el-button>
        <el-button @click="handleSave" :loading="saving" type="primary">
          <el-icon><Check /></el-icon>保存
        </el-button>
        <el-button @click="showVersions = true">
          <el-icon><Clock /></el-icon>版本历史
        </el-button>
      </div>
    </div>

    <div class="editor-layout">
      <!-- Editor Area -->
      <div class="editor-panel card">
        <div class="editor-toolbar">
          <span class="editor-label">Rhai 脚本编辑器</span>
          <div class="toolbar-actions">
            <el-input v-model="changeNote" placeholder="变更说明（可选）" size="small" style="width: 200px;" />
          </div>
        </div>
        <div class="editor-container" ref="editorContainer"></div>
      </div>

      <!-- Output Panel -->
      <div class="output-panel card animate-fade-in-up" style="animation-delay: 160ms;">
        <div class="output-header">
          <span>输出</span>
          <el-tag v-if="testResult" size="small" :type="testResult.success ? 'success' : 'danger'" effect="dark">
            {{ testResult.success ? '成功' : '失败' }} · {{ testResult.duration_ms }}ms
          </el-tag>
        </div>
        <pre class="output-content" :class="{ error: testResult && !testResult.success }">{{ outputText || '点击「测试运行」查看输出...' }}</pre>
      </div>
    </div>

    <!-- Version History Drawer -->
    <el-drawer v-model="showVersions" title="版本历史" size="480px">
      <div class="version-list" v-loading="versionsLoading">
        <div class="version-item" v-for="v in versions" :key="v.id" @click="handleRollback(v)">
          <div class="version-header">
            <el-tag size="small" effect="plain">v{{ v.version }}</el-tag>
            <span class="version-time">{{ formatDate(v.created_at) }}</span>
          </div>
          <p class="version-note">{{ v.change_note || '无说明' }}</p>
          <pre class="version-preview">{{ v.content.slice(0, 100) }}...</pre>
        </div>
        <el-empty v-if="versions.length === 0" description="暂无版本记录" />
      </div>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { ref, onBeforeUnmount, watch, computed } from 'vue'
import { useRoute } from 'vue-router'
import { ElMessage } from 'element-plus'
import { scriptApi, type ScriptItem, type ScriptVersionItem, type TestScriptResult } from '@/api/script'
import { formatDate, confirmAction } from '@/utils'
import EditorWorker from 'monaco-editor/esm/vs/editor/editor.worker?worker'

;(self as any).MonacoEnvironment = {
  getWorker: () => new EditorWorker()
}

const route = useRoute()
const scriptId = computed(() => String(route.params.id || ''))

const script = ref<ScriptItem | null>(null)
const loading = ref(false)
const saving = ref(false)
const testing = ref(false)
const showVersions = ref(false)
const versionsLoading = ref(false)
const versions = ref<ScriptVersionItem[]>([])
const testResult = ref<TestScriptResult | null>(null)
const editorContainer = ref<HTMLElement>()
const changeNote = ref('')
const outputText = ref('')

const scriptContent = ref('')
let editor: any = null
let monacoRef: any = null
let resizeObserver: ResizeObserver | null = null
let updatingFromEditor = false
let syncTimer = 0

function forceSync() {
  if (!editor) return
  const target = scriptContent.value
  if (editor.getValue() !== target) {
    updatingFromEditor = true
    editor.setValue(target)
    updatingFromEditor = false
  }
  editor.layout()
}

async function loadScript() {
  if (!scriptId.value) return
  loading.value = true
  try {
    const res = await scriptApi.get(scriptId.value)
    script.value = res.data
    scriptContent.value = res.data.content || ''
  } catch {
    // API errors are handled by axios interceptor
  } finally {
    loading.value = false
  }
}

function registerRhaiLanguage(monaco: any) {
  if (monaco.languages.getLanguages().some((l: any) => l.id === 'rhai')) return
  monaco.languages.register({ id: 'rhai' })
  monaco.languages.setMonarchTokensProvider('rhai', {
    keywords: ['let', 'const', 'if', 'else', 'while', 'loop', 'for', 'in', 'fn', 'return', 'throw', 'try', 'catch', 'true', 'false', 'nil', 'this', 'switch', 'import', 'export', 'as', 'type_of', 'print', 'debug', 'break', 'continue'],
    typeKeywords: ['int', 'float', 'bool', 'string', 'char', 'Dynamic', 'Array', 'Map'],
    operators: ['=', '>', '<', '!', '~', '?', ':', '==', '<=', '>=', '!=', '&&', '||', '++', '--', '+', '-', '*', '/', '&', '|', '^', '%', '<<', '>>', '+=', '-=', '*=', '/='],
    symbols: /[=><!~?:&|+\-*\/\^%]+/,
    tokenizer: {
      root: [
        [/[a-z_$][\w$]*/, { cases: { '@keywords': 'keyword', '@typeKeywords': 'type', '@default': 'identifier' } }],
        [/[A-Z][\w$]*/, 'type.identifier'],
        { include: '@whitespace' },
        [/[{}()\[\]]/, '@brackets'],
        [/@symbols/, { cases: { '@operators': 'operator', '@default': '' } }],
        [/\d*\.\d+([eE][\-+]?\d+)?/, 'number.float'],
        [/\d+/, 'number'],
        [/"([^"\\]|\\.)*$/, 'string.invalid'],
        [/"/, { token: 'string.quote', bracket: '@open', next: '@string' }],
      ],
      comment: [
        [/[^\/*]+/, 'comment'],
        [/\/\*/, 'comment', '@push'],
        ['\\*/', 'comment', '@pop'],
        [/[\/*]/, 'comment']
      ],
      string: [
        [/[^\\"]+/, 'string'],
        [/"/, { token: 'string.quote', bracket: '@close', next: '@pop' }]
      ],
      whitespace: [
        [/[ \t\r\n]+/, 'white'],
        [/\/\*/, 'comment', '@comment'],
        [/\/\/.*$/, 'comment'],
      ],
    }
  })
}

function tryCreateEditor(): boolean {
  if (editor) return true
  const container = editorContainer.value
  if (!container || !monacoRef) return false

  try {
    registerRhaiLanguage(monacoRef)

    editor = monacoRef.editor.create(container, {
      value: scriptContent.value,
      language: 'rhai',
      theme: 'vs-dark',
      fontFamily: "'JetBrains Mono', 'Fira Code', monospace",
      fontSize: 14,
      lineHeight: 22,
      minimap: { enabled: false },
      padding: { top: 16, bottom: 16 },
      scrollBeyondLastLine: false,
      wordWrap: 'on',
      automaticLayout: true,
      tabSize: 4,
      renderLineHighlight: 'all',
      bracketPairColorization: { enabled: true },
      smoothScrolling: true,
      cursorBlinking: 'smooth',
      cursorSmoothCaretAnimation: 'on',
    })

    editor.onDidChangeModelContent(() => {
      if (updatingFromEditor) return
      scriptContent.value = editor.getValue()
    })

    resizeObserver = new ResizeObserver(() => editor?.layout())
    resizeObserver.observe(container)

    forceSync()

    return true
  } catch (e: any) {
    console.error('[ScriptEditor] Monaco create failed:', e)
    editor = null
    return false
  }
}

// Step 1: Start loading data AND Monaco chunk immediately during setup (before mount).
const loadDataPromise = loadScript()
const loadMonacoPromise = import('monaco-editor').then(m => {
  monacoRef = m
}).catch(e => {
  console.error('[ScriptEditor] Monaco import failed:', e)
})

// Step 2: When the template ref is set (container is in DOM), try creating the editor.
// This fires AFTER the DOM renders, regardless of transition state.
watch(editorContainer, async (container) => {
  if (!container || editor) return

  await loadDataPromise
  await loadMonacoPromise

  if (!tryCreateEditor()) return

  forceSync()
  startSyncPolling()
}, { flush: 'post' })

// Step 3: When script content changes (data loaded after editor created), push to editor.
watch(scriptContent, () => {
  if (!editor || updatingFromEditor) return
  forceSync()
})

function startSyncPolling() {
  if (syncTimer) return
  let retries = 0
  syncTimer = window.setInterval(() => {
    forceSync()
    retries++
    if (retries >= 20 || (editor && scriptContent.value && editor.getValue() === scriptContent.value)) {
      clearInterval(syncTimer)
      syncTimer = 0
    }
  }, 100)
}

async function handleSave() {
  if (!scriptId.value) return
  saving.value = true
  try {
    await scriptApi.update(scriptId.value, {
      content: scriptContent.value,
      change_note: changeNote.value || undefined,
    })
    ElMessage.success('脚本保存成功')
    changeNote.value = ''
    loadScript()
  } finally {
    saving.value = false
  }
}

async function handleTest() {
  if (!scriptId.value) return
  testing.value = true
  testResult.value = null
  outputText.value = ''
  try {
    const res = await scriptApi.test(scriptId.value, { content: scriptContent.value })
    testResult.value = res.data
    if (res.data.success) {
      outputText.value = res.data.output
    } else {
      outputText.value = res.data.error || res.data.output || '执行失败'
    }
  } catch {
    outputText.value = '测试请求失败'
  } finally {
    testing.value = false
  }
}

async function loadVersions() {
  if (!scriptId.value) return
  versionsLoading.value = true
  try {
    const res = await scriptApi.getVersions(scriptId.value)
    versions.value = res.data
  } finally {
    versionsLoading.value = false
  }
}

async function handleRollback(v: ScriptVersionItem) {
  if (!scriptId.value) return
  const ok = await confirmAction(`确定回滚到版本 ${v.version} 吗？当前内容将保存为新版本。`)
  if (!ok) return
  await scriptApi.rollback(scriptId.value, v.version)
  ElMessage.success(`已回滚到版本 ${v.version}`)
  showVersions.value = false
  loadScript()
}

watch(showVersions, (val) => { if (val) loadVersions() })

watch(scriptId, async (newId, oldId) => {
  if (!newId) return
  if (newId === oldId && script.value) return
  testResult.value = null
  outputText.value = ''
  changeNote.value = ''
  await loadScript()
})

onBeforeUnmount(() => {
  if (syncTimer) clearInterval(syncTimer)
  resizeObserver?.disconnect()
  resizeObserver = null
  editor?.dispose()
  editor = null
  monacoRef = null
})
</script>

<style scoped>
.page-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  margin-bottom: var(--space-4);
}
.title-row {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  margin-top: var(--space-2);
}
.page-title {
  font-size: var(--text-2xl);
}
.header-actions {
  display: flex;
  gap: var(--space-2);
}

.editor-layout {
  display: grid;
  grid-template-columns: 1fr 380px;
  gap: var(--space-4, 16px);
  height: calc(100vh - 200px);
  min-height: 500px;
}

.editor-panel {
  display: flex;
  flex-direction: column;
  overflow: hidden;
  padding: 0 !important;
  height: 100%;
}
.editor-toolbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: var(--space-3, 12px) var(--space-4, 16px);
  border-bottom: 1px solid var(--color-border, #e5e7eb);
  flex-shrink: 0;
  height: 52px;
}
.editor-label {
  font-size: var(--text-sm, 14px);
  font-weight: var(--font-medium, 500);
  color: var(--color-text-secondary, #6b7280);
}
.editor-container {
  flex: 1;
  min-height: 400px;
  height: calc(100% - 52px);
  position: relative;
  background: #1e1e1e;
  border-radius: 0 0 var(--radius-lg, 12px) var(--radius-lg, 12px);
  overflow: hidden;
}

.output-panel {
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.output-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: var(--space-3);
  font-size: var(--text-sm);
  font-weight: var(--font-semibold);
}
.output-content {
  flex: 1;
  background: var(--color-bg-input);
  padding: var(--space-4);
  border-radius: var(--radius-md);
  font-family: var(--font-mono);
  font-size: var(--text-sm);
  color: var(--color-text-secondary);
  overflow: auto;
  white-space: pre-wrap;
  line-height: 1.6;
}
.output-content.error {
  color: var(--color-error);
}

.version-list {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}
.version-item {
  padding: var(--space-3);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: all var(--transition-fast);
}
.version-item:hover {
  border-color: var(--color-primary);
  background: var(--color-primary-bg);
}
.version-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: var(--space-2);
}
.version-time {
  font-size: var(--text-xs);
  color: var(--color-text-muted);
}
.version-note {
  font-size: var(--text-sm);
  color: var(--color-text-secondary);
  margin-bottom: var(--space-2);
}
.version-preview {
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  color: var(--color-text-muted);
  background: var(--color-bg-input);
  padding: var(--space-2);
  border-radius: var(--radius-sm);
  overflow: hidden;
  max-height: 60px;
}
</style>
