<script setup lang="ts">
// 登录页：密码由后端用配置里的 Argon2 哈希校验，成功后写入 HttpOnly Cookie。
import { ref } from 'vue';
import { useRouter } from 'vue-router';
import { api } from '@/src/api';

const password = ref('');
const router = useRouter();

async function submit() {
  try {
    await api.login(password.value);
    ElMessage.success('登录成功');
    await router.push('/admin/posts');
  } catch {
    ElMessage.error('登录失败，请检查密码');
  }
}
</script>

<template>
  <section class="mx-auto max-w-md rounded-lg bg-white p-6">
    <h1 class="mb-4 text-2xl font-bold">管理登录</h1>
    <el-input v-model="password" type="password" placeholder="管理员密码" show-password @keyup.enter="submit" />
    <el-button class="mt-4 w-full" type="primary" @click="submit">登录</el-button>
  </section>
</template>
