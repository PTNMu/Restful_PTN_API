use crate::{
    error::AppError,
    models::{
        paginasi::{PER_PAGE_DEFAULT, PER_PAGE_MAKS, PaginationMeta},
        prodi::{ProdiDenganRujukan, ProdiPage},
    },
};

#[derive(Debug, Clone, Copy)]
pub struct Paginasi {
    pub page: u32,
    pub per_page: u32,
}

impl Paginasi {
    pub fn baru(page: Option<u32>, per_page: Option<u32>) -> Result<Self, AppError> {
        let page = page.unwrap_or(1);
        let per_page = per_page.unwrap_or(PER_PAGE_DEFAULT);
        if page == 0 {
            return Err(AppError::BadRequest("page harus minimal 1".to_string()));
        }
        if per_page == 0 || per_page > PER_PAGE_MAKS {
            return Err(AppError::BadRequest(format!(
                "per_page harus antara 1 dan {PER_PAGE_MAKS}"
            )));
        }
        Ok(Self { page, per_page })
    }

    pub fn offset(&self) -> i64 {
        (i64::from(self.page) - 1) * i64::from(self.per_page)
    }

    pub fn limit(&self) -> i64 {
        i64::from(self.per_page)
    }

    pub fn meta(&self, total: i64) -> PaginationMeta {
        let limit = self.limit();
        let total_pages = if total == 0 {
            0
        } else {
            (total - 1) / limit + 1
        };
        PaginationMeta {
            page: self.page,
            per_page: self.per_page,
            total,
            total_pages,
            has_next: i64::from(self.page) < total_pages,
        }
    }

    pub fn ke_prodi_page(&self, data: Vec<ProdiDenganRujukan>, total: i64) -> ProdiPage {
        ProdiPage {
            pagination: self.meta(total),
            data,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Paginasi;

    #[test]
    fn meta_halaman_berikutnya_dan_batas_akhir() {
        let pag = Paginasi::baru(Some(1), Some(20)).unwrap();
        assert_eq!(pag.offset(), 0);
        let meta = pag.meta(45);
        assert_eq!(meta.total_pages, 3);
        assert!(meta.has_next);

        let terakhir = Paginasi::baru(Some(3), Some(20)).unwrap();
        assert_eq!(terakhir.offset(), 40);
        assert!(!terakhir.meta(45).has_next);
        assert!(!terakhir.meta(0).has_next);
    }

    #[test]
    fn parameter_di_luar_rentang_ditolak() {
        assert!(Paginasi::baru(Some(0), None).is_err());
        assert!(Paginasi::baru(None, Some(0)).is_err());
        assert!(Paginasi::baru(None, Some(101)).is_err());
        assert!(Paginasi::baru(None, None).is_ok());
    }
}
