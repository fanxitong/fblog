//! 通用响应类型。

use serde::{Deserialize, Serialize};

/// 分页结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page<T> {
    /// 当前页数据。
    pub items: Vec<T>,
    /// 当前页码，从 1 开始。
    pub page: u64,
    /// 每页条数。
    pub per_page: u64,
    /// 总条数。
    pub total: u64,
}

impl<T> Page<T> {
    /// 由总条数计算总页数。
    pub fn total_pages(&self) -> u64 {
        if self.per_page == 0 {
            return 0;
        }
        self.total.div_ceil(self.per_page)
    }
}

/// 统一错误响应，前端可直接显示 `message`。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    pub message: String,
}
