<script setup lang="ts">
// 归档页：按年月分组展示已发布文章。
import { onMounted, ref } from 'vue';
import { api } from '@/src/api';
import type { ArchiveItem } from '@/src/types';

const groups = ref<ArchiveItem[]>([]);
onMounted(async () => {
  groups.value = await api.archive();
});
</script>

<template>
  <section class="space-y-6">
    <h1 class="text-2xl font-bold">归档</h1>
    <div v-for="group in groups" :key="group.month" class="rounded-lg bg-white p-4">
      <h2 class="mb-2 text-lg font-semibold">{{ group.month }}</h2>
      <ul class="space-y-2">
        <li v-for="post in group.posts" :key="post.slug">
          <router-link :to="`/posts/${post.slug}`" class="text-blue-600 hover:underline">
            {{ post.title }}
          </router-link>
        </li>
      </ul>
    </div>
    <el-empty v-if="groups.length === 0" description="暂无归档" />
  </section>
</template>
