<script setup lang="ts">
// 首页：文章列表、关键词搜索与分页。
import { onMounted, ref } from 'vue';
import { useRoute } from 'vue-router';
import { api } from '@/src/api';
import type { PostSummary } from '@/src/types';

const route = useRoute();
const posts = ref<PostSummary[]>([]);
const keyword = ref('');
const page = ref(1);
const perPage = 10;
const total = ref(0);
const loading = ref(false);

async function load() {
  loading.value = true;
  try {
    // 标签页通过查询参数传入 tag，首页搜索框使用 q。
    const tag = typeof route.query.tag === 'string' ? route.query.tag : undefined;
    const result = await api.posts({ page: page.value, per_page: perPage, q: keyword.value, tag });
    posts.value = result.items;
    total.value = result.total;
  } finally {
    loading.value = false;
  }
}

function search() {
  page.value = 1;
  void load();
}

onMounted(load);
</script>

<template>
  <section class="space-y-4">
    <div class="flex gap-2">
      <el-input v-model="keyword" placeholder="搜索文章" clearable @keyup.enter="search" />
      <el-button type="primary" @click="search">搜索</el-button>
    </div>

    <el-card v-for="post in posts" :key="post.slug" shadow="hover">
      <router-link :to="`/posts/${post.slug}`" class="text-lg font-semibold hover:underline">
        {{ post.title }}
      </router-link>
      <p class="mt-1 text-xs text-slate-500">{{ post.date.slice(0, 10) }} · {{ post.tags.join(' / ') }}</p>
      <p class="mt-2 text-sm text-slate-600">{{ post.excerpt }}</p>
    </el-card>

    <el-empty v-if="!loading && posts.length === 0" description="暂无文章" />

    <div class="flex justify-center">
      <el-pagination
        v-model:current-page="page"
        :page-size="perPage"
        :total="total"
        layout="prev, pager, next"
        @current-change="load"
      />
    </div>
  </section>
</template>
