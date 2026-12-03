<script setup lang="ts">
// 应用外壳：统一站点标题与导航，页面内容由 router-view 渲染。
import { onMounted, ref } from 'vue';
import { api } from '@/src/api';
import type { SiteInfo } from '@/src/types';

const site = ref<SiteInfo>({ title: 'fblog', description: '个人博客', base_url: '' });

onMounted(async () => {
  try {
    site.value = await api.site();
    document.title = site.value.title;
  } catch {
    // 站点信息接口不可用时保留默认值，不影响页面渲染。
  }
});
</script>

<template>
  <header class="border-b border-slate-200 bg-white">
    <div class="mx-auto flex max-w-4xl items-center justify-between px-4 py-4">
      <router-link to="/" class="text-xl font-bold text-slate-900">{{ site.title }}</router-link>
      <nav class="flex gap-4 text-sm text-slate-600">
        <router-link to="/">首页</router-link>
        <router-link to="/tags">标签</router-link>
        <router-link to="/archive">归档</router-link>
        <router-link to="/about">关于</router-link>
        <router-link to="/admin/posts">管理</router-link>
      </nav>
    </div>
  </header>
  <main class="mx-auto max-w-4xl px-4 py-8">
    <router-view />
  </main>
</template>
