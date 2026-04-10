<template>
  <div class="script-list-page">
    <div class="page-header animate-fade-in-up">
      <div>
        <h1 class="page-title">脚本管理</h1>
        <p class="page-desc">创建和管理 Rhai 脚本</p>
      </div>
      <el-button type="primary" @click="showCreateDialog = true">
        <el-icon><Plus /></el-icon>创建脚本
      </el-button>
    </div>

    <div class="filters card animate-fade-in-up" style="animation-delay: 80ms;">
      <el-input v-model="keyword" placeholder="搜索脚本..." clearable style="width: 260px;" @clear="loadData" @keyup.enter="loadData">
        <template #prefix><el-icon><Search /></el-icon></template>
      </el-input>
      <el-button @click="loadData"><el-icon><Refresh /></el-icon>刷新</el-button>
    </div>

    <div class="scripts-grid stagger-children">
      <div class="script-card card" v-for="script in scripts" :key="script.id">
        <div class="script-header">
          <h3 class="script-name">{{ script.name }}</h3>
          <el-tag size="small" effect="plain">v{{ script.version }}</el-tag>
        </div>
        <p class="script-desc">{{ script.description || '暂无描述' }}</p>
        <pre class="script-preview"><code>{{ script.content.slice(0, 150) }}{{ script.content.length > 150 ? '...' : '' }}</code></pre>
        <div class="script-footer">
          <span class="script-time">{{ formatDate(script.updated_at) }}</span>
          <div class="script-actions">
            <el-button size="small" type="primary" text @click="$router.push(`/scripts/${script.id}/edit`)">
              <el-icon><Edit /></el-icon>编辑
            </el-button>
            <el-button size="small" type="danger" text @click="handleDelete(script)">
              <el-icon><Delete /></el-icon>
            </el-button>
          </div>
        </div>
      </div>
    </div>

    <div class="pagination-area" v-if="total > pageSize">
      <el-pagination v-model:current-page="page" :total="total" :page-size="pageSize" layout="prev, pager, next" @current-change="loadData" />
    </div>

    <el-empty v-if="!loading && scripts.length === 0" description="暂无脚本，点击创建按钮添加" />

    <!-- Create Dialog -->
    <el-dialog v-model="showCreateDialog" title="创建脚本" width="500px" destroy-on-close>
      <el-form :model="createForm" ref="createFormRef" :rules="createRules" label-width="80px">
        <el-form-item label="名称" prop="name">
          <el-input v-model="createForm.name" placeholder="脚本名称" />
        </el-form-item>
        <el-form-item label="描述">
          <el-input v-model="createForm.description" type="textarea" :rows="2" placeholder="描述（可选）" />
        </el-form-item>
        <el-form-item label="内容" prop="content">
          <el-input v-model="createForm.content" type="textarea" :rows="8" placeholder="// 输入 Rhai 脚本代码&#10;let msg = &quot;Hello World&quot;;&#10;print(msg);" style="font-family: var(--font-mono);" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showCreateDialog = false">取消</el-button>
        <el-button type="primary" :loading="submitting" @click="handleCreate">创建</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { ElMessage, type FormInstance, type FormRules } from 'element-plus'
import { scriptApi, type ScriptItem } from '@/api/script'
import { formatDate, confirmAction } from '@/utils'

const scripts = ref<ScriptItem[]>([])
const total = ref(0)
const page = ref(1)
const pageSize = ref(12)
const keyword = ref('')
const loading = ref(false)
const showCreateDialog = ref(false)
const submitting = ref(false)
const createFormRef = ref<FormInstance>()

const createForm = reactive({ name: '', description: '', content: '' })
const createRules: FormRules = {
  name: [{ required: true, message: '请输入脚本名称', trigger: 'blur' }],
  content: [{ required: true, message: '请输入脚本内容', trigger: 'blur' }],
}

async function loadData() {
  loading.value = true
  try {
    const res = await scriptApi.list({ page: page.value, page_size: pageSize.value, keyword: keyword.value })
    scripts.value = res.data.items
    total.value = res.data.total
  } finally {
    loading.value = false
  }
}

async function handleCreate() {
  const valid = await createFormRef.value?.validate().catch(() => false)
  if (!valid) return
  submitting.value = true
  try {
    await scriptApi.create(createForm)
    ElMessage.success('脚本创建成功')
    showCreateDialog.value = false
    Object.assign(createForm, { name: '', description: '', content: '' })
    loadData()
  } finally {
    submitting.value = false
  }
}

async function handleDelete(script: ScriptItem) {
  const ok = await confirmAction(`确定删除脚本「${script.name}」吗？`)
  if (!ok) return
  await scriptApi.delete(script.id)
  ElMessage.success('脚本已删除')
  loadData()
}

onMounted(() => {
  loadData()
  import('monaco-editor').catch(() => {})
})
</script>

<style scoped>
.page-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  margin-bottom: var(--space-4);
}
.page-title { font-size: var(--text-2xl); margin-bottom: var(--space-1); }
.page-desc { color: var(--color-text-muted); font-size: var(--text-sm); }

.filters {
  display: flex;
  gap: var(--space-3);
  margin-bottom: var(--space-4);
  padding: var(--space-4) var(--space-6);
}

.scripts-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
  gap: var(--space-4);
}

.script-card {
  display: flex;
  flex-direction: column;
  cursor: default;
  transition: all var(--transition-fast);
}
.script-card:hover {
  border-color: var(--color-primary);
  box-shadow: var(--shadow-glow-sm);
}

.script-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: var(--space-2);
}
.script-name {
  font-size: var(--text-base);
  font-weight: var(--font-semibold);
}
.script-desc {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
  margin-bottom: var(--space-3);
}
.script-preview {
  background: var(--color-bg-input);
  padding: var(--space-3);
  border-radius: var(--radius-md);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  color: var(--color-text-secondary);
  overflow: hidden;
  max-height: 80px;
  flex: 1;
  margin-bottom: var(--space-3);
}
.script-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding-top: var(--space-3);
  border-top: 1px solid var(--color-border);
}
.script-time {
  font-size: var(--text-xs);
  color: var(--color-text-muted);
}
.script-actions {
  display: flex;
  gap: var(--space-1);
}

.pagination-area {
  display: flex;
  justify-content: center;
  margin-top: var(--space-6);
}
</style>
