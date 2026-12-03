<script setup lang="ts">
// 标签页：展示每个标签的文章数，点击进入首页按标签筛选。
import { onMounted, ref } from 'vue';
import { api } from '@/src/api';
import type { TagInfo } from '@/src/types';

const tags = ref<TagInfo[]>([]);
onMounted(async () => {
  tags.value = await api.tags();
});
</script>

<template>
  <section>
    <h1 class="mb-4 text-2xl font-bold">标签</h1>
    <div class="flex flex-wrap gap-3">
      <router-link v-for="tag in tags" :key="tag.slug" :to="{ path: '/', query: { tag: tag.name } }">
        <el-tag size="large" type="info">{{ tag.name }} · {{ tag.count }}</el-tag>
      </router-link>
    </div>
    <el-empty v-if="tags.length === 0" description="暂无标签" />
  </section>
</template>
