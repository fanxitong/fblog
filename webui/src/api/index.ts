import type {
  AdminPost,
  ArchiveItem,
  Page,
  PostDetail,
  PostSummary,
  PostWriteRequest,
  SiteInfo,
  TagInfo,
} from '@/src/types';

// 统一请求封装：携带 Cookie 以便管理端 JWT 生效，错误在前端统一抛出。
async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`/api${path}`, {
    credentials: 'include',
    ...init,
    headers: {
      'Content-Type': 'application/json',
      ...init?.headers,
    },
  });
  if (!response.ok) {
    const text = await response.text();
    throw new Error(`请求失败（${response.status}）：${text}`);
  }
  return (await response.json()) as T;
}

/** 查询参数类型。 */
export interface PostQuery {
  page?: number;
  per_page?: number;
  tag?: string;
  q?: string;
}

/** 公开 API 与后台 API 的类型化封装。 */
export const api = {
  site: () => request<SiteInfo>('/site'),
  posts: (query: PostQuery = {}) => {
    const params = new URLSearchParams();
    Object.entries(query).forEach(([key, value]) => {
      if (value !== undefined && value !== '') params.set(key, String(value));
    });
    const suffix = params.toString();
    return request<Page<PostSummary>>(`/posts${suffix ? `?${suffix}` : ''}`);
  },
  post: (slug: string) => request<PostDetail>(`/posts/${encodeURIComponent(slug)}`),
  tags: () => request<TagInfo[]>('/posts/tags'),
  archive: () => request<ArchiveItem[]>('/posts/archive'),

  login: (password: string) =>
    request<{ ok: boolean }>('/admin/login', {
      method: 'POST',
      body: JSON.stringify({ password }),
    }),
  logout: () => request<{ ok: boolean }>('/admin/logout', { method: 'POST' }),
  adminPosts: () => request<AdminPost[]>('/admin/posts'),
  savePost: (data: PostWriteRequest) =>
    request<AdminPost>('/admin/posts', { method: 'POST', body: JSON.stringify(data) }),
  deletePost: (slug: string) =>
    request<{ ok: boolean }>(`/admin/posts/${encodeURIComponent(slug)}`, { method: 'DELETE' }),
  publish: (slug: string) =>
    request<{ ok: boolean }>(`/admin/posts/${encodeURIComponent(slug)}/publish`, {
      method: 'POST',
    }),
  exportPost: (slug: string) =>
    request<{ ok: boolean; path: string }>(`/admin/posts/${encodeURIComponent(slug)}/export`, {
      method: 'POST',
    }),
  importPosts: (overwriteSync = false) =>
    request<{ created: number; updated: number; failed: string[] }>('/admin/import', {
      method: 'POST',
      body: JSON.stringify({ overwrite_sync: overwriteSync }),
    }),
  prerenderAll: () => request<{ ok: boolean; count: number }>('/admin/posts/_/prerender', { method: 'POST' }),
};
