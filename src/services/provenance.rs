pub const STATUS_VALID: [&str; 2] = ["resmi", "estimasi"];

/// Format tanggal ISO `YYYY-MM-DD` dengan bulan 1-12 dan hari 1-31.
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
    tahun >= 2000 && (1..=12).contains(&bulan) && (1..=31).contains(&hari)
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
        assert!(!tanggal_iso_valid(""));
    }
}
