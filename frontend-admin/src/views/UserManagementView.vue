<template>
  <div class="user-management-page">
    <div class="page-header animate-fade-in-up">
      <div>
        <h1 class="page-title">用户管理</h1>
        <p class="page-desc">管理系统用户账号与权限</p>
      </div>
      <el-button type="primary" @click="showCreateDialog = true">
        <el-icon><Plus /></el-icon>创建用户
      </el-button>
    </div>

    <div class="card animate-fade-in-up" style="animation-delay: 80ms;">
      <el-table :data="users" v-loading="loading" stripe>
        <el-table-column prop="username" label="用户名" width="160" />
        <el-table-column prop="email" label="邮箱" min-width="200">
          <template #default="{ row }">{{ row.email || '-' }}</template>
        </el-table-column>
        <el-table-column prop="role" label="角色" width="100">
          <template #default="{ row }">
            <el-tag size="small" :type="row.role === 'admin' ? 'warning' : 'info'" effect="dark">{{ row.role === 'admin' ? '管理员' : '用户' }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="is_active" label="状态" width="80">
          <template #default="{ row }">
            <el-tag size="small" :type="row.is_active ? 'success' : 'danger'" effect="plain">{{ row.is_active ? '活跃' : '禁用' }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="160">
          <template #default="{ row }">
            <el-button size="small" type="primary" text @click="handleEdit(row)">编辑</el-button>
            <el-button size="small" type="danger" text @click="handleDelete(row)" :disabled="row.username === 'admin'">删除</el-button>
          </template>
        </el-table-column>
      </el-table>
      <div class="pagination-area">
        <el-pagination v-model:current-page="page" :total="total" :page-size="pageSize" layout="total, prev, pager, next" @current-change="loadData" />
      </div>
    </div>

    <!-- Create User Dialog -->
    <el-dialog v-model="showCreateDialog" title="创建用户" width="440px" destroy-on-close>
      <el-form :model="createForm" ref="createFormRef" :rules="createRules" label-width="80px">
        <el-form-item label="用户名" prop="username">
          <el-input v-model="createForm.username" placeholder="用户名" />
        </el-form-item>
        <el-form-item label="密码" prop="password">
          <el-input v-model="createForm.password" type="password" placeholder="密码" show-password />
        </el-form-item>
        <el-form-item label="邮箱" prop="email">
          <el-input v-model="createForm.email" placeholder="邮箱（可选）" />
        </el-form-item>
        <el-form-item label="角色">
          <el-select v-model="createForm.role" style="width: 100%;">
            <el-option label="普通用户" value="user" />
            <el-option label="管理员" value="admin" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showCreateDialog = false">取消</el-button>
        <el-button type="primary" :loading="submitting" @click="handleCreate">创建</el-button>
      </template>
    </el-dialog>

    <!-- Edit User Dialog -->
    <el-dialog v-model="showEditDialog" title="编辑用户" width="440px" destroy-on-close>
      <el-form :model="editForm" label-width="80px">
        <el-form-item label="邮箱">
          <el-input v-model="editForm.email" placeholder="邮箱" />
        </el-form-item>
        <el-form-item label="角色">
          <el-select v-model="editForm.role" style="width: 100%;">
            <el-option label="普通用户" value="user" />
            <el-option label="管理员" value="admin" />
          </el-select>
        </el-form-item>
        <el-form-item label="状态">
          <el-switch v-model="editForm.is_active" active-text="活跃" inactive-text="禁用" />
        </el-form-item>
        <el-form-item label="新密码">
          <el-input v-model="editForm.password" type="password" placeholder="留空则不修改" show-password />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showEditDialog = false">取消</el-button>
        <el-button type="primary" :loading="submitting" @click="handleUpdate">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { ElMessage, type FormInstance, type FormRules } from 'element-plus'
import { authApi, type RegisterParams, type UserInfo } from '@/api/auth'
import { confirmAction } from '@/utils'

const users = ref<UserInfo[]>([])
const total = ref(0)
const page = ref(1)
const pageSize = ref(20)
const loading = ref(false)
const showCreateDialog = ref(false)
const showEditDialog = ref(false)
const submitting = ref(false)
const editingUser = ref<UserInfo | null>(null)
const createFormRef = ref<FormInstance>()

const createForm = reactive({ username: '', password: '', email: '', role: 'user' })
const validateEmail = (_rule: any, value: string, callback: any) => {
  if (!value || !value.trim()) {
    callback()
    return
  }
  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/
  if (!emailRegex.test(value)) {
    callback(new Error('请输入正确的邮箱格式'))
  } else {
    callback()
  }
}

const createRules: FormRules = {
  username: [{ required: true, message: '请输入用户名', trigger: 'blur' }],
  password: [{ required: true, min: 6, message: '密码至少6个字符', trigger: 'blur' }],
  email: [{ validator: validateEmail, trigger: 'blur' }],
}

const editForm = reactive({ email: '', role: 'user', is_active: true, password: '' })

async function loadData() {
  loading.value = true
  try {
    const res = await authApi.listUsers({ page: page.value, page_size: pageSize.value })
    users.value = res.data.items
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
    const payload: RegisterParams = {
      username: createForm.username,
      password: createForm.password,
      role: createForm.role,
    }
    if (createForm.email.trim()) {
      payload.email = createForm.email.trim()
    }
    await authApi.register(payload)
    ElMessage.success('用户创建成功')
    showCreateDialog.value = false
    Object.assign(createForm, { username: '', password: '', email: '', role: 'user' })
    loadData()
  } finally {
    submitting.value = false
  }
}

function handleEdit(user: UserInfo) {
  editingUser.value = user
  Object.assign(editForm, { email: user.email || '', role: user.role, is_active: user.is_active, password: '' })
  showEditDialog.value = true
}

async function handleUpdate() {
  if (!editingUser.value) return
  submitting.value = true
  try {
    const params: any = { email: editForm.email || undefined, role: editForm.role, is_active: editForm.is_active }
    if (editForm.password) params.password = editForm.password
    await authApi.updateUser(editingUser.value.id, params)
    ElMessage.success('用户更新成功')
    showEditDialog.value = false
    loadData()
  } finally {
    submitting.value = false
  }
}

async function handleDelete(user: UserInfo) {
  const ok = await confirmAction(`确定删除用户「${user.username}」吗？`)
  if (!ok) return
  await authApi.deleteUser(user.id)
  ElMessage.success('用户已删除')
  loadData()
}

onMounted(loadData)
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
.pagination-area {
  display: flex;
  justify-content: flex-end;
  margin-top: var(--space-4);
}
</style>
