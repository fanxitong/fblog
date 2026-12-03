<script setup lang="ts">
// 文章编辑器：元数据表单 + Markdown 实时预览。
import MarkdownIt from 'markdown-it';
import { computed, onMounted, ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { api } from '@/src/api';
import type { PostWriteRequest } from '@/src/types';

const route = useRoute();
const router = useRouter();
const slug = ref('');
const title = ref('');
const tagsText = ref('');
const body = ref('');
const published = ref(false);
const loading = ref(false);

// 预览禁用原始 HTML，避免编辑内容里注入脚本。
const markdown = new MarkdownIt({ html: false, linkify: true, typographer: true });
const previewHtml = computed(() => markdown.render(body.value));

onMounted(async () => {
  const target = String(route.params.slug ?? '');
  if (!target) return;
  loading.value = true;
  try {
    const all = await api.adminPosts();
    const post = all.find((item) => item.slug === target);
    if (!post) throw new Error('文章不存在');
    slug.value = post.slug;
    title.value = post.title;
    tagsText.value = post.tags.join(', ');
    body.value = post.body;
    published.value = post.published;
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : '加载失败');
  } finally {
    loading.value = false;
  }
});

async function save() {
  const data: PostWriteRequest = {
    slug: slug.value.trim(),
    title: title.value.trim(),
    excerpt: null,
    body: body.value,
    tags: tagsText.value
      .split(',')
      .map((tag) => tag.trim())
      .filter(Boolean),
    published: published.value,
  };
  try {
    await api.savePost(data);
    ElMessage.success('保存成功');
    await router.push('/admin/posts');
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : '保存失败');
  }
}
</script>

<template>
  <section v-loading="loading" class="space-y-4">
    <div class="flex items-center justify-between">
      <h1 class="text-2xl font-bold">{{ slug ? '编辑文章' : '新建文章' }}</h1>
      <el-button type="primary" @click="save">保存</el-button>
    </div>

    <div class="grid gap-4 rounded-lg bg-white p-4 md:grid-cols-2">
      <el-input v-model="slug" placeholder="slug（小写字母、数字、连字符）" />
      <el-input v-model="title" placeholder="标题" />
      <el-input v-model="tagsText" placeholder="标签，用逗号分隔" />
      <el-switch v-model="published" active-text="已发布" inactive-text="草稿" />
    </div>

    <div class="grid gap-4 md:grid-cols-2">
      <el-input v-model="body" type="textarea" :rows="22" placeholder="Markdown 正文" />
      <div class="prose overflow-auto rounded-lg bg-white p-4" v-html="previewHtml" />
    </div>
  </section>
</template>
