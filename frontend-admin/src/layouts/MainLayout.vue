<template>
  <div class="layout">
    <!-- Sidebar -->
    <aside class="sidebar" :class="{ collapsed: sidebarCollapsed }">
      <div class="sidebar-header">
        <div class="logo-area">
          <el-icon class="logo-icon" :size="28"><Monitor /></el-icon>
          <span v-show="!sidebarCollapsed" class="logo-text text-gradient">RhaiForge</span>
        </div>
        <el-button class="collapse-btn" text @click="sidebarCollapsed = !sidebarCollapsed">
          <el-icon><Fold v-if="!sidebarCollapsed" /><Expand v-else /></el-icon>
        </el-button>
      </div>

      <nav class="sidebar-nav">
        <router-link
          v-for="item in navItems"
          :key="item.path"
          :to="item.path"
          class="nav-item"
          :class="{ active: isActive(item.path) }"
          v-show="!item.adminOnly || authStore.isAdmin"
        >
          <el-icon :size="20"><component :is="item.icon" /></el-icon>
          <span v-show="!sidebarCollapsed" class="nav-label">{{ item.label }}</span>
        </router-link>
      </nav>

      <div class="sidebar-footer">
        <div class="user-info" v-show="!sidebarCollapsed">
          <el-icon :size="16"><User /></el-icon>
          <span class="username">{{ authStore.user?.username }}</span>
          <el-tag size="small" :type="authStore.isAdmin ? 'warning' : 'info'" effect="dark">
            {{ authStore.isAdmin ? '管理员' : '用户' }}
          </el-tag>
        </div>
        <el-button text class="logout-btn" @click="handleLogout">
          <el-icon><SwitchButton /></el-icon>
          <span v-show="!sidebarCollapsed">退出</span>
        </el-button>
      </div>
    </aside>

    <!-- Main Content -->
    <main class="main-content">
      <router-view v-slot="{ Component, route: viewRoute }">
        <transition name="page" mode="out-in">
          <component :is="Component" :key="viewRoute.fullPath" />
        </transition>
      </router-view>
    </main>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { confirmAction } from '@/utils'

const route = useRoute()
const authStore = useAuthStore()
const sidebarCollapsed = ref(false)

const navItems = [
  { path: '/dashboard', label: '仪表盘', icon: 'DataAnalysis', adminOnly: false },
  { path: '/tasks', label: '任务管理', icon: 'List', adminOnly: false },
  { path: '/scripts', label: '脚本管理', icon: 'Document', adminOnly: false },
  { path: '/executions', label: '执行日志', icon: 'Timer', adminOnly: false },
  { path: '/users', label: '用户管理', icon: 'UserFilled', adminOnly: true },
]

function isActive(path: string): boolean {
  return route.path.startsWith(path)
}

async function handleLogout() {
  const confirmed = await confirmAction('确定要退出登录吗？', '退出确认')
  if (confirmed) {
    authStore.logout()
  }
}
</script>

<style scoped>
.layout {
  display: flex;
  min-height: 100vh;
}

.sidebar {
  width: var(--sidebar-width);
  background: var(--color-bg-sidebar);
  border-right: 1px solid var(--color-border);
  display: flex;
  flex-direction: column;
  transition: width var(--transition-normal);
  position: fixed;
  top: 0;
  left: 0;
  bottom: 0;
  z-index: 100;
  overflow: hidden;
}

.sidebar.collapsed {
  width: var(--sidebar-collapsed);
}

.sidebar-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-4);
  height: var(--header-height);
  border-bottom: 1px solid var(--color-border);
}

.logo-area {
  display: flex;
  align-items: center;
  gap: var(--space-2);
}

.logo-icon {
  color: var(--color-primary);
  flex-shrink: 0;
}

.logo-text {
  font-family: var(--font-heading);
  font-size: var(--text-lg);
  font-weight: var(--font-bold);
  white-space: nowrap;
}

.collapse-btn {
  color: var(--color-text-muted) !important;
  padding: 4px !important;
}

.sidebar-nav {
  flex: 1;
  padding: var(--space-2);
  display: flex;
  flex-direction: column;
  gap: 2px;
  overflow-y: auto;
}

.nav-item {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: var(--space-3) var(--space-3);
  border-radius: var(--radius-md);
  color: var(--color-text-secondary);
  text-decoration: none;
  transition: all var(--transition-fast);
  white-space: nowrap;
  cursor: pointer;
}

.nav-item:hover {
  color: var(--color-text-primary);
  background: var(--color-primary-bg);
}

.nav-item.active {
  color: var(--color-primary-light);
  background: var(--color-primary-bg);
  box-shadow: inset 3px 0 0 var(--color-primary);
}

.nav-label {
  font-size: var(--text-sm);
  font-weight: var(--font-medium);
}

.sidebar-footer {
  padding: var(--space-3);
  border-top: 1px solid var(--color-border);
}

.user-info {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-2) var(--space-1);
  margin-bottom: var(--space-2);
  color: var(--color-text-secondary);
  font-size: var(--text-sm);
}

.username {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
}

.logout-btn {
  width: 100%;
  justify-content: flex-start;
  color: var(--color-text-muted) !important;
  gap: var(--space-2);
}

.logout-btn:hover {
  color: var(--color-error) !important;
}

.main-content {
  flex: 1;
  margin-left: var(--sidebar-width);
  padding: var(--space-6);
  min-height: 100vh;
  transition: margin-left var(--transition-normal);
  max-width: calc(100vw - var(--sidebar-width));
}

.sidebar.collapsed + .main-content,
.sidebar.collapsed ~ .main-content {
  margin-left: var(--sidebar-collapsed);
  max-width: calc(100vw - var(--sidebar-collapsed));
}
</style>
