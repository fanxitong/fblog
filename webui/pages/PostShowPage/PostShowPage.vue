<script setup lang="ts">
// 文章详情：正文 HTML 由后端消毒后提供，前端只负责展示与目录跳转。
import { onMounted, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import { api } from '@/src/api';
import type { PostDetail } from '@/src/types';

const route = useRoute();
const post = ref<PostDetail | null>(null);

async function load() {
  const slug = String(route.params.slug ?? '');
  post.value = await api.post(slug);
  document.title = `${post.value.title} - fblog`;
}

onMounted(load);
watch(() => route.params.slug, load);
</script>

<template>
  <article v-if="post">
    <h1 class="mb-2 text-3xl font-bold">{{ post.title }}</h1>
    <p class="mb-6 text-sm text-slate-500">{{ post.date.slice(0, 10) }} · {{ post.tags.join(' / ') }}</p>

    <nav v-if="post.toc.length" class="mb-6 rounded-lg bg-white p-4 text-sm">
      <p class="font-semibold">目录</p>
      <a
        v-for="item in post.toc"
        :key="item.id"
        :href="`#${item.id}`"
        class="block text-slate-600 hover:text-blue-600"
        :style="{ paddingLeft: `${(item.level - 1) * 12}px` }"
      >
        {{ item.text }}
      </a>
    </nav>

    <div class="prose rounded-lg bg-white p-6" v-html="post.html" />

    <p v-if="post.cnblogs_url" class="mt-6 text-sm">
      同步地址：<a :href="post.cnblogs_url" target="_blank" class="text-blue-600">博客园</a>
    </p>
  </article>
</template>
