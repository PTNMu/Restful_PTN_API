pub const STATUS_VALID: [&str; 2] = ["resmi", "estimasi"];

/// Format tanggal ISO `YYYY-MM-DD` dengan tanggal kalender yang benar-benar ada.
pub fn tanggal_iso_valid(tanggal: &str) -> bool {
    let bytes = tanggal.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let Ok(tahun) = tanggal[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(bulan) = tanggal[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(hari) = tanggal[8..10].parse::<u32>() else {
        return false;
    };
    if tahun < 2000 || !(1..=12).contains(&bulan) || hari < 1 {
        return false;
    }
    let kabisat = tahun % 4 == 0 && (tahun % 100 != 0 || tahun % 400 == 0);
    let max_hari = match bulan {
        2 if kabisat => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    hari <= max_hari
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tanggal_iso_validasi() {
        assert!(tanggal_iso_valid("2026-12-28"));
        assert!(!tanggal_iso_valid("28-12-2026"));
        assert!(!tanggal_iso_valid("2026-13-01"));
        assert!(!tanggal_iso_valid("2026-12-32"));
        assert!(!tanggal_iso_valid("2026-02-31"));
        assert!(!tanggal_iso_valid("2026-04-31"));
        assert!(tanggal_iso_valid("2024-02-29"));
        assert!(!tanggal_iso_valid("2026-02-29"));
        assert!(!tanggal_iso_valid(""));
    }
}
