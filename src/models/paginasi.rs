use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub const PER_PAGE_DEFAULT: u32 = 20;
pub const PER_PAGE_MAKS: u32 = 100;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PaginationMeta {
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
    pub total_pages: i64,
    pub has_next: bool,
}
