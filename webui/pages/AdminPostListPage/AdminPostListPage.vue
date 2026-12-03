<script setup lang="ts">
// 文章管理页：草稿/发布状态、博客园同步状态与常用操作。
import { onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { api } from '@/src/api';
import type { AdminPost } from '@/src/types';

const posts = ref<AdminPost[]>([]);
const router = useRouter();

async function load() {
  try {
    posts.value = await api.adminPosts();
  } catch {
    await router.push('/admin/login');
  }
}

async function publish(slug: string) {
  try {
    await api.publish(slug);
    ElMessage.success('已发布并同步');
    await load();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : '发布失败');
  }
}

async function exportPost(slug: string) {
  try {
    await api.exportPost(slug);
    ElMessage.success('已导出 Markdown');
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : '导出失败');
  }
}

async function remove(slug: string) {
  try {
    await api.deletePost(slug);
    ElMessage.success('已删除');
    await load();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : '删除失败');
  }
}

async function importPosts() {
  try {
    const result = await api.importPosts();
    ElMessage.success(`导入完成：新增 ${result.created}，更新 ${result.updated}`);
    await load();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : '导入失败');
  }
}

async function prerender() {
  try {
    const result = await api.prerenderAll();
    ElMessage.success(`已生成 ${result.count} 个静态页`);
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : '预渲染失败');
  }
}

onMounted(load);
</script>

<template>
  <section class="space-y-4">
    <div class="flex items-center justify-between">
      <h1 class="text-2xl font-bold">文章管理</h1>
      <div class="flex gap-2">
        <el-button @click="importPosts">从 md 导入</el-button>
        <el-button @click="prerender">重新生成静态页</el-button>
        <el-button type="primary" @click="router.push('/admin/editor/')">新建文章</el-button>
      </div>
    </div>

    <el-table :data="posts" stripe>
      <el-table-column prop="title" label="标题" min-width="160" />
      <el-table-column prop="slug" label="slug" min-width="140" />
      <el-table-column label="状态" width="100">
        <template #default="{ row }">
          <el-tag :type="row.published ? 'success' : 'warning'">
            {{ row.published ? '已发布' : '草稿' }}
          </el-tag>
        </template>
      </el-table-column>
      <el-table-column label="博客园" min-width="160">
        <template #default="{ row }">
          <span v-if="row.cnblogs_sync_error" class="text-red-600">{{ row.cnblogs_sync_error }}</span>
          <span v-else-if="row.cnblogs_post_id">已同步 #{{ row.cnblogs_post_id }}</span>
          <span v-else class="text-slate-400">未同步</span>
        </template>
      </el-table-column>
      <el-table-column label="操作" width="280">
        <template #default="{ row }">
          <el-button link type="primary" @click="router.push(`/admin/editor/${row.slug}`)">编辑</el-button>
          <el-button link type="primary" @click="publish(row.slug)">发布/同步</el-button>
          <el-button link @click="exportPost(row.slug)">导出 md</el-button>
          <el-button link type="danger" @click="remove(row.slug)">删除</el-button>
        </template>
      </el-table-column>
    </el-table>
    <el-empty v-if="posts.length === 0" description="暂无文章" />
  </section>
</template>
