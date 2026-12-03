import '@/css/app.css';
import { createApp } from 'vue';
import { createRouter, createWebHistory } from 'vue-router';
import App from '@/src/App.vue';

// 管理端与文章详情按需加载，减小首屏 JS 体积（服务器只有 2Mbps 带宽）。
const WelcomePage = () => import('@/pages/WelcomePage');
const PostShowPage = () => import('@/pages/PostShowPage');
const TagsPage = () => import('@/pages/TagsPage');
const ArchivePage = () => import('@/pages/ArchivePage');
const AboutPage = () => import('@/pages/AboutPage');
const LoginPage = () => import('@/pages/LoginPage');
const AdminPostListPage = () => import('@/pages/AdminPostListPage');
const PostEditorPage = () => import('@/pages/PostEditorPage');

// 路由与后端职责分离：后端只提供 API，前端负责页面导航。
const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', component: WelcomePage, meta: { title: '首页' } },
    { path: '/posts/:slug', component: PostShowPage, meta: { title: '文章' } },
    { path: '/tags', component: TagsPage, meta: { title: '标签' } },
    { path: '/archive', component: ArchivePage, meta: { title: '归档' } },
    { path: '/about', component: AboutPage, meta: { title: '关于' } },
    { path: '/admin/login', component: LoginPage, meta: { title: '登录' } },
    { path: '/admin/posts', component: AdminPostListPage, meta: { title: '文章管理' } },
    { path: '/admin/editor/:slug?', component: PostEditorPage, meta: { title: '编辑器' } },
  ],
  scrollBehavior: () => ({ top: 0 }),
});

createApp(App).use(router).mount('#app');
