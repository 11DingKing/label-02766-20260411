<template>
  <div class="dashboard-page">
    <div class="page-header animate-fade-in-up">
      <h1 class="page-title">仪表盘</h1>
      <p class="page-desc">系统概览与快捷操作</p>
    </div>

    <!-- Stats Cards -->
    <div class="stats-grid stagger-children">
      <div class="stat-card" v-for="stat in statCards" :key="stat.label">
        <div class="stat-icon" :style="{ background: stat.bg }">
          <el-icon :size="24" :color="stat.color"><component :is="stat.icon" /></el-icon>
        </div>
        <div class="stat-info">
          <span class="stat-value">{{ stat.value }}</span>
          <span class="stat-label">{{ stat.label }}</span>
        </div>
      </div>
    </div>

    <!-- Charts & Recent Activity -->
    <div class="dashboard-grid">
      <div class="card animate-fade-in-up" style="animation-delay: 300ms;">
        <div class="card-header">
          <h3>成功率</h3>
        </div>
        <div class="success-rate-display">
          <div class="rate-circle">
            <svg viewBox="0 0 120 120" class="rate-svg">
              <circle cx="60" cy="60" r="52" fill="none" stroke="var(--color-neutral-700)" stroke-width="8" />
              <circle
                cx="60" cy="60" r="52"
                fill="none"
                stroke="var(--color-success)"
                stroke-width="8"
                stroke-linecap="round"
                :stroke-dasharray="`${(stats?.success_rate || 0) * 3.267} 326.7`"
                transform="rotate(-90 60 60)"
                class="rate-progress"
              />
            </svg>
            <span class="rate-text">{{ (stats?.success_rate || 0).toFixed(1) }}%</span>
          </div>
          <p class="rate-desc">任务执行成功率</p>
        </div>
      </div>

      <div class="card recent-card animate-fade-in-up" style="animation-delay: 400ms;">
        <div class="card-header">
          <h3>最近执行</h3>
          <router-link to="/executions" class="view-all">查看全部</router-link>
        </div>
        <div class="recent-list" v-if="stats?.recent_executions?.length">
          <div
            class="recent-item"
            v-for="exec in stats.recent_executions"
            :key="exec.id"
          >
            <div class="recent-status">
              <span class="status-dot" :class="exec.status"></span>
            </div>
            <div class="recent-info">
              <span class="recent-name">{{ exec.task_name || '未知任务' }}</span>
              <span class="recent-time">{{ formatDate(exec.started_at) }}</span>
            </div>
            <el-tag size="small" :type="getStatusType(exec.status)" effect="dark">
              {{ getStatusLabel(exec.status) }}
            </el-tag>
          </div>
        </div>
        <el-empty v-else description="暂无执行记录" :image-size="80" />
      </div>
    </div>

    <!-- Quick Actions -->
    <div class="quick-actions card animate-fade-in-up" style="animation-delay: 500ms;">
      <h3>快捷操作</h3>
      <div class="actions-grid">
        <router-link to="/tasks" class="action-btn">
          <el-icon :size="24"><Plus /></el-icon>
          <span>创建任务</span>
        </router-link>
        <router-link to="/scripts" class="action-btn">
          <el-icon :size="24"><EditPen /></el-icon>
          <span>编写脚本</span>
        </router-link>
        <router-link to="/executions" class="action-btn">
          <el-icon :size="24"><Timer /></el-icon>
          <span>执行日志</span>
        </router-link>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { executionApi, type DashboardStats } from '@/api/execution'
import { formatDate, getStatusType, getStatusLabel } from '@/utils'

const stats = ref<DashboardStats | null>(null)
const loading = ref(false)

const statCards = computed(() => [
  {
    label: '任务总数',
    value: stats.value?.total_tasks ?? 0,
    icon: 'List',
    color: '#6366F1',
    bg: 'rgba(99, 102, 241, 0.12)',
  },
  {
    label: '活跃任务',
    value: stats.value?.active_tasks ?? 0,
    icon: 'VideoPlay',
    color: '#10B981',
    bg: 'rgba(16, 185, 129, 0.12)',
  },
  {
    label: '脚本总数',
    value: stats.value?.total_scripts ?? 0,
    icon: 'Document',
    color: '#8B5CF6',
    bg: 'rgba(139, 92, 246, 0.12)',
  },
  {
    label: '执行次数',
    value: stats.value?.total_executions ?? 0,
    icon: 'Timer',
    color: '#F59E0B',
    bg: 'rgba(245, 158, 11, 0.12)',
  },
  {
    label: '运行中',
    value: stats.value?.running_executions ?? 0,
    icon: 'Loading',
    color: '#3B82F6',
    bg: 'rgba(59, 130, 246, 0.12)',
  },
])

onMounted(async () => {
  loading.value = true
  try {
    const res = await executionApi.getDashboardStats()
    stats.value = res.data
  } catch (e) {
    // handled by interceptor
  } finally {
    loading.value = false
  }
})
</script>

<style scoped>
.dashboard-page {
  width: 100%;
  max-width: none;
}

.page-header {
  margin-bottom: var(--space-6);
}
.page-title {
  font-size: var(--text-2xl);
  margin-bottom: var(--space-1);
}
.page-desc {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: var(--space-4);
  margin-bottom: var(--space-6);
}

.stat-card {
  background: var(--color-bg-card);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-lg);
  padding: var(--space-4) var(--space-6);
  display: flex;
  align-items: center;
  gap: var(--space-4);
  transition: all var(--transition-fast);
}
.stat-card:hover {
  border-color: var(--color-border-hover);
  transform: translateY(-2px);
}

.stat-icon {
  width: 48px;
  height: 48px;
  border-radius: var(--radius-lg);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.stat-value {
  display: block;
  font-family: var(--font-heading);
  font-size: var(--text-2xl);
  font-weight: var(--font-bold);
  color: var(--color-text-primary);
}

.stat-label {
  font-size: var(--text-sm);
  color: var(--color-text-muted);
}

.dashboard-grid {
  display: grid;
  grid-template-columns: minmax(280px, 320px) minmax(0, 1fr);
  gap: var(--space-4);
  margin-bottom: var(--space-6);
}

.card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: var(--space-4);
}
.card-header h3 {
  font-size: var(--text-base);
  font-weight: var(--font-semibold);
}
.view-all {
  font-size: var(--text-sm);
  color: var(--color-primary-light);
}

.success-rate-display {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: var(--space-4) 0;
}
.rate-circle {
  position: relative;
  width: 120px;
  height: 120px;
}
.rate-svg {
  width: 100%;
  height: 100%;
}
.rate-progress {
  transition: stroke-dasharray 1s cubic-bezier(0.4, 0, 0.2, 1);
}
.rate-text {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  font-family: var(--font-heading);
  font-size: var(--text-xl);
  font-weight: var(--font-bold);
  color: var(--color-success);
}
.rate-desc {
  margin-top: var(--space-3);
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.recent-list {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}
.recent-item {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-md);
  transition: background var(--transition-fast);
}
.recent-item:hover {
  background: var(--color-bg-card-hover);
}
.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--color-neutral-500);
}
.status-dot.completed { background: var(--color-success); }
.status-dot.running { background: var(--color-warning); animation: pulse-glow 2s infinite; }
.status-dot.failed { background: var(--color-error); }
.recent-info {
  flex: 1;
  min-width: 0;
}
.recent-name {
  display: block;
  font-size: var(--text-sm);
  font-weight: var(--font-medium);
  color: var(--color-text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.recent-time {
  font-size: var(--text-xs);
  color: var(--color-text-muted);
}

.quick-actions h3 {
  font-size: var(--text-base);
  margin-bottom: var(--space-4);
}
.actions-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
  gap: var(--space-4);
}
.action-btn {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-6) var(--space-8);
  border-radius: var(--radius-lg);
  background: var(--color-bg-elevated);
  border: 1px solid var(--color-border);
  color: var(--color-text-secondary);
  text-decoration: none;
  transition: all var(--transition-fast);
  font-size: var(--text-sm);
  width: 100%;
}
.action-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary-light);
  transform: translateY(-2px);
  box-shadow: var(--shadow-glow-sm);
}

@media (max-width: 1024px) {
  .dashboard-grid {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 768px) {
  .stats-grid {
    grid-template-columns: repeat(2, 1fr);
  }
}
</style>
