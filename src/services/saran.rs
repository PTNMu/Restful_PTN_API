use std::collections::BTreeMap;

use crate::models::bandingkan::BandingkanRequest;

const MAKS_FOKUS: usize = 3;

pub(super) struct Kandidat {
    pub kode: String,
    pub topik: String,
    pub nilai_user: f64,
    pub nilai_referensi: Option<f64>,
    pub selisih: Option<f64>,
    pub alasan: String,
    pub saran: String,
    bobot: f64,
}

pub(super) fn pilih_kandidat(
    req: &BandingkanRequest,
    metrik_ref: &BTreeMap<String, f64>,
) -> Vec<Kandidat> {
    if req.jalur != "snbt" {
        return vec![];
    }
    let mut kandidat: Vec<Kandidat> = req
        .skor
        .iter()
        .filter(|(metrik, _)| metrik.as_str() != "skor_total")
        .filter_map(|(metrik, &nilai_user)| {
            let &nilai_ref = metrik_ref.get(metrik)?;
            if nilai_user >= nilai_ref {
                return None;
            }
            let gap = (nilai_user - nilai_ref).abs();
            let topik = label_metrik(metrik);
            Some(Kandidat {
                kode: metrik.clone(),
                alasan: format!(
                    "Skor {topik} {} poin di bawah referensi.",
                    format_angka(gap)
                ),
                saran: format!(
                    "Fokus memperkuat {topik}; kejar selisih {} poin dari referensi.",
                    format_angka(gap)
                ),
                topik,
                nilai_user,
                nilai_referensi: Some(nilai_ref),
                selisih: Some(nilai_user - nilai_ref),
                bobot: gap,
            })
        })
        .collect();
    kandidat.sort_by(|a, b| {
        b.bobot
            .total_cmp(&a.bobot)
            .then_with(|| a.kode.cmp(&b.kode))
    });
    kandidat.truncate(MAKS_FOKUS);
    kandidat
}

fn label_metrik(metrik: &str) -> String {
    match metrik {
        "pu" => "Penalaran Umum".to_string(),
        "ppu" => "Pengetahuan dan Pemahaman Umum".to_string(),
        "pbm" => "Pemahaman Bacaan dan Menulis".to_string(),
        "pk" => "Pengetahuan Kuantitatif".to_string(),
        "literasi_bahasa_indonesia" => "Literasi dalam Bahasa Indonesia".to_string(),
        "literasi_ilmu_pengetahuan" => "Literasi Ilmu Pengetahuan".to_string(),
        "literasi_bahasa_inggris" => "Literasi dalam Bahasa Inggris".to_string(),
        "penalaran_matematika" => "Penalaran Matematika".to_string(),
        "skor_total" => "Skor Total".to_string(),
        lain => lain.to_string(),
    }
}

fn format_angka(nilai: f64) -> String {
    if nilai.fract().abs() < 1e-9 {
        return format!("{nilai:.0}");
    }
    format!("{nilai:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}
