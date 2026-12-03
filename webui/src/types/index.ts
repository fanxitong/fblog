// 与 Rust 侧 DTO 对应的 TypeScript 类型，字段保持一致。

/** 文章列表项。 */
export interface PostSummary {
  slug: string;
  title: string;
  excerpt: string;
  date: string;
  tags: string[];
  published: boolean;
}

/** 目录项。 */
export interface TocItem {
  text: string;
  id: string;
  level: number;
}

/** 文章详情。 */
export interface PostDetail {
  slug: string;
  title: string;
  html: string;
  raw: string;
  date: string;
  tags: string[];
  toc: TocItem[];
  cnblogs_url: string | null;
}

/** 分页结果。 */
export interface Page<T> {
  items: T[];
  page: number;
  per_page: number;
  total: number;
}

/** 标签及文章数。 */
export interface TagInfo {
  name: string;
  slug: string;
  count: number;
}

/** 归档分组。 */
export interface ArchiveItem {
  month: string;
  posts: PostSummary[];
}

/** 站点信息。 */
export interface SiteInfo {
  title: string;
  description: string;
  base_url: string;
}

/** 后台文章视图。 */
export interface AdminPost {
  slug: string;
  title: string;
  body: string;
  tags: string[];
  published: boolean;
  cnblogs_post_id: string | null;
  cnblogs_synced_at: string | null;
  cnblogs_sync_error: string | null;
  updated_at: string;
}

/** 新建或更新文章的请求体。 */
export interface PostWriteRequest {
  slug: string;
  title: string;
  excerpt?: string | null;
  body: string;
  tags: string[];
  published: boolean;
}
