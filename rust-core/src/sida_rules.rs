/// กติกาพิกัดพื้นที่จริงของสำนักงานเกษตรอำเภอสีดา จ.นครราชสีมา (5 ตำบล 50 หมู่บ้าน)
/// ใช้เป็น Core Engine สำหรับแผนและรายงานผล T&V

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedPlace {
    pub location_raw: String,
    pub target_count: String,
    pub detail: Option<String>,
}

pub fn tambon_moo_count(tambon: &str) -> u32 {
    match tambon.trim() {
        "หนองตาดใหญ่" => 9,
        "สีดา" => 11,
        "โนนประดู่" => 10,
        "โพนทอง" => 10,
        "สามเมือง" => 10,
        _ => 10,
    }
}

pub const SIDA_TAMBONS: [&str; 5] = ["โนนประดู่", "โพนทอง", "สามเมือง", "สีดา", "หนองตาดใหญ่"];

/// เลือกหมู่บ้านจาก pool โดยเน้นหมู่ที่ยังไม่เคยไป (visit_counts น้อยสุดก่อน)
pub fn pick_from_pool(pool: &[u32], count: usize, seed: u64, visit_counts: &[u32]) -> Vec<u32> {
    if pool.is_empty() || count == 0 {
        return Vec::new();
    }
    let mut cands: Vec<u32> = pool.to_vec();
    let take = count.min(cands.len());
    let mut out = Vec::with_capacity(take);
    let mut rng = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);

    for _ in 0..take {
        let min_v = cands
            .iter()
            .map(|&m| visit_counts.get(m as usize).copied().unwrap_or(0))
            .min()
            .unwrap_or(0);
        let least: Vec<u32> = cands
            .iter()
            .copied()
            .filter(|&m| visit_counts.get(m as usize).copied().unwrap_or(0) == min_v)
            .collect();
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let idx = ((rng >> 16) as usize) % least.len();
        let chosen = least[idx];
        out.push(chosen);
        if let Some(pos) = cands.iter().position(|&x| x == chosen) {
            cands.remove(pos);
        }
    }
    out.sort_unstable();
    out
}

fn format_moos(moos: &[u32], tambon: &str) -> String {
    let list: Vec<String> = moos.iter().map(|m| m.to_string()).collect();
    format!("หมู่ {} ตำบล{}", list.join(", "), tambon)
}

fn contains_any(text: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|p| text.contains(p))
}

fn contains_ascii_word(text: &str, word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    let bytes = text.as_bytes();
    let wlen = word.len();
    let mut start = 0;
    while let Some(rel) = text[start..].find(word) {
        let idx = start + rel;
        let before_ok = idx == 0 || !bytes[idx - 1].is_ascii_alphanumeric();
        let after_idx = idx + wlen;
        let after_ok = after_idx >= bytes.len() || !bytes[after_idx].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}

/// ตัดสินพิกัดจริงของกิจกรรมในอำเภอสีดา (ตรงตามเงื่อนไขจริง 100%)
pub fn resolve_sida_locked_place(
    act_text: &str,
    det_text: &str,
    tambon_name: &str,
    seed: u64,
    visit_counts: &[u32],
) -> Option<LockedPlace> {
    let txt = format!("{} {}", act_text, det_text).to_lowercase();
    let tam = tambon_name.trim();

    // 1) สุขภาพพืช / แปลงพยากรณ์ (ข้ามตำบล — ล็อก 2 จุดจริง: หมู่ 7 ต.โพนทอง และ หมู่ 3 ต.สามเมือง)
    if contains_any(&txt, &["สุขภาพพืช", "แปลงพยากรณ์"]) {
        let loc = if seed % 2 == 0 {
            "หมู่ 7 ตำบลโพนทอง"
        } else {
            "หมู่ 3 ตำบลสามเมือง"
        };
        return Some(LockedPlace {
            location_raw: loc.to_string(),
            target_count: "1".to_string(),
            detail: Some("สำรวจติดตามสถานการณ์การระบาดของศัตรูพืชและสุขภาพพืชในพื้นที่".to_string()),
        });
    }

    // 2) ศดปช. / ศูนย์จัดการดินปุ๋ยชุมชน
    if contains_any(&txt, &["ศดปช", "ดินปุ๋ย"]) {
        return Some(LockedPlace {
            location_raw: "หมู่ 4 ตำบลสามเมือง".to_string(),
            target_count: "10".to_string(),
            detail: None,
        });
    }

    // 3) ศจช. / ศูนย์จัดการศัตรูพืชชุมชน
    if contains_any(&txt, &["ศจช", "ศูนย์จัดการศัตรูพืช"]) {
        let loc = if seed % 2 == 0 {
            "หมู่ 4 ตำบลสามเมือง"
        } else {
            "หมู่ 7 ตำบลโพนทอง"
        };
        return Some(LockedPlace {
            location_raw: loc.to_string(),
            target_count: "30".to_string(),
            detail: None,
        });
    }

    // 4) ข้อมูลสารสนเทศ / ทะเบียนเกษตรกร (DATA MANAGEMENT): 2-4 หมู่ในตำบลตัวเอง บ้านละ 50 คน
    if !tam.is_empty() && contains_any(&txt, &["ข้อมูลสารสนเทศ", "ทะเบียนเกษตรกร", "data management"]) {
        let max_moo = tambon_moo_count(tam);
        let pool: Vec<u32> = (1..=max_moo).collect();
        let pick_cnt = (2 + (seed % 3) as usize).min(max_moo as usize);
        let moos = pick_from_pool(&pool, pick_cnt, seed, visit_counts);
        return Some(LockedPlace {
            location_raw: format_moos(&moos, tam),
            target_count: (moos.len() * 50).to_string(),
            detail: None,
        });
    }

    // 5) เกษตรที่เป็นมิตรกับสิ่งแวดล้อม / หยุดเผา: 3-4 หมู่ในตำบลรับผิดชอบ (หรือทุกตำบลหากไม่ระบุ) บ้านละ 30 คน
    if contains_any(&txt, &["มิตรกับสิ่งแวดล้อม", "หยุดเผา"]) {
        let chosen_tam = if !tam.is_empty() {
            tam
        } else {
            SIDA_TAMBONS[(seed as usize) % SIDA_TAMBONS.len()]
        };
        let max_moo = tambon_moo_count(chosen_tam);
        let pool: Vec<u32> = (1..=max_moo).collect();
        let pick_cnt = (3 + (seed % 2) as usize).min(max_moo as usize);
        let moos = pick_from_pool(&pool, pick_cnt, seed, visit_counts);
        return Some(LockedPlace {
            location_raw: format_moos(&moos, chosen_tam),
            target_count: (moos.len() * 30).to_string(),
            detail: None,
        });
    }

    // 6) เกษตรอินทรีย์ & พัฒนา/ยกระดับคุณภาพมาตรฐานสินค้าเกษตร (GAP): 3-4 หมู่ บ้านละ 5 คน
    if !tam.is_empty()
        && (contains_any(
            &txt,
            &[
                "เกษตรอินทรีย์",
                "พัฒนาคุณภาพสินค้าเกษตร",
                "ยกระดับคุณภาพมาตรฐานสินค้าเกษตร",
            ],
        ) || contains_ascii_word(&txt, "gap"))
    {
        let max_moo = tambon_moo_count(tam);
        let pool: Vec<u32> = (1..=max_moo).collect();
        let pick_cnt = (3 + (seed % 2) as usize).min(max_moo as usize);
        let moos = pick_from_pool(&pool, pick_cnt, seed, visit_counts);
        return Some(LockedPlace {
            location_raw: format_moos(&moos, tam),
            target_count: (moos.len() * 5).to_string(),
            detail: None,
        });
    }

    // 7) ศพก. / ศูนย์เรียนรู้การเพิ่มประสิทธิภาพการผลิตสินค้าเกษตร
    if contains_any(&txt, &["ศพก", "ศูนย์เรียนรู้การเพิ่มประสิทธิภาพ"]) {
        if tam == "สามเมือง" {
            return Some(LockedPlace {
                location_raw: "หมู่ 4 ตำบลสามเมือง".to_string(),
                target_count: "10".to_string(),
                detail: Some("ติดตามเยี่ยมเยียนศูนย์เรียนรู้การเพิ่มประสิทธิภาพการผลิตสินค้าเกษตร (ศพก. หลัก)".to_string()),
            });
        }
        if tam == "หนองตาดใหญ่" {
            let moos = pick_from_pool(&[4, 5], 1, seed, visit_counts);
            return Some(LockedPlace {
                location_raw: format_moos(&moos, "หนองตาดใหญ่"),
                target_count: "10".to_string(),
                detail: Some("ติดตามเยี่ยมเยียนศูนย์เรียนรู้การเพิ่มประสิทธิภาพการผลิตสินค้าเกษตร (ศพก. เครือข่าย)".to_string()),
            });
        }
    }

    // 8) วิสาหกิจชุมชน (54 กลุ่มจริงตามทะเบียน วสช. อ.สีดา)
    if contains_any(&txt, &["วิสาหกิจ"]) {
        let smce: Option<&[u32]> = match tam {
            "สีดา" => Some(&[3, 5, 6, 8, 10, 11]),
            "โพนทอง" => Some(&[4, 7, 10]),
            "โนนประดู่" => Some(&[1, 3, 4, 5, 6, 8, 9, 10]),
            "สามเมือง" => Some(&[3, 4, 6]),
            "หนองตาดใหญ่" => Some(&[1, 3, 4, 5, 6, 9]),
            _ => None,
        };
        if let Some(pool) = smce {
            let moos = pick_from_pool(pool, 1, seed, visit_counts);
            return Some(LockedPlace {
                location_raw: format_moos(&moos, tam),
                target_count: "30".to_string(),
                detail: None,
            });
        }
    }

    // 9) เกษตรแปลงใหญ่ (รวมกลุ่มเมล็ดพันธุ์ข้าว / ศูนย์ข้าว)
    if contains_any(&txt, &["แปลงใหญ่", "เมล็ดพันธุ์ข้าว", "ศูนย์ข้าว"]) {
        let big: Option<&[u32]> = match tam {
            "สีดา" => Some(&[5, 7, 8, 9]),
            "โพนทอง" => Some(&[4, 10]),
            "โนนประดู่" => Some(&[3, 8]),
            "สามเมือง" => Some(&[3]),
            "หนองตาดใหญ่" => Some(&[5, 6]),
            _ => None,
        };
        if let Some(pool) = big {
            let moos = pick_from_pool(pool, 1, seed, visit_counts);
            return Some(LockedPlace {
                location_raw: format_moos(&moos, tam),
                target_count: "30".to_string(),
                detail: None,
            });
        }
    }

    // 10) เงื่อนไขเฉพาะ ต.หนองตาดใหญ่
    if tam == "หนองตาดใหญ่" {
        if contains_any(&txt, &["smart farmer", "ysf", "young smart"]) {
            let mode = seed % 3;
            let (loc, cnt) = match mode {
                0 => ("หมู่ 3 ตำบลหนองตาดใหญ่", "2"),
                1 => ("หมู่ 5 ตำบลหนองตาดใหญ่", "1"),
                _ => ("หมู่ 3, 5 ตำบลหนองตาดใหญ่", "3"),
            };
            return Some(LockedPlace {
                location_raw: loc.to_string(),
                target_count: cnt.to_string(),
                detail: None,
            });
        }
        if contains_any(&txt, &["แม่บ้าน", "กลุ่มเกษตรกร", "3ก", "องค์กรเกษตรกร"]) {
            let moos = pick_from_pool(&[2, 3, 4, 5, 8, 9], 1, seed, visit_counts);
            return Some(LockedPlace {
                location_raw: format_moos(&moos, "หนองตาดใหญ่"),
                target_count: "30".to_string(),
                detail: None,
            });
        }
        if contains_any(&txt, &["มูลค่าสูง"]) {
            let moos = pick_from_pool(&[2, 3, 8, 9], 1, seed, visit_counts);
            return Some(LockedPlace {
                location_raw: format_moos(&moos, "หนองตาดใหญ่"),
                target_count: "10".to_string(),
                detail: None,
            });
        }
        if contains_any(&txt, &["zoning", "agri-map", "agrimap"]) {
            let cnt = 2 + (seed % 3) as usize; // 2-4 หมู่
            let moos = pick_from_pool(&[2, 3, 8, 9], cnt, seed, visit_counts);
            return Some(LockedPlace {
                location_raw: format_moos(&moos, "หนองตาดใหญ่"),
                target_count: (moos.len() * 2).to_string(),
                detail: None,
            });
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plant_health_sites() {
        let p0 = resolve_sida_locked_place("โครงการส่งเสริมการจัดการสุขภาพพืช", "", "หนองตาดใหญ่", 0, &[]).unwrap();
        let p1 = resolve_sida_locked_place("สำรวจแปลงพยากรณ์", "", "หนองตาดใหญ่", 1, &[]).unwrap();
        assert_eq!(p0.location_raw, "หมู่ 7 ตำบลโพนทอง");
        assert_eq!(p1.location_raw, "หมู่ 3 ตำบลสามเมือง");
        assert_eq!(p0.target_count, "1");
        assert_eq!(p1.target_count, "1");
    }

    #[test]
    fn test_nongtadyai_locked_activities() {
        let smce = resolve_sida_locked_place("โครงการส่งเสริมวิสาหกิจชุมชน", "", "หนองตาดใหญ่", 2, &[]).unwrap();
        assert!(smce.location_raw.contains("ตำบลหนองตาดใหญ่"));
        assert_eq!(smce.target_count, "30");

        let big = resolve_sida_locked_place("โครงการระบบส่งเสริมเกษตรแบบแปลงใหญ่", "", "หนองตาดใหญ่", 0, &[]).unwrap();
        assert!(big.location_raw == "หมู่ 5 ตำบลหนองตาดใหญ่" || big.location_raw == "หมู่ 6 ตำบลหนองตาดใหญ่");

        let spk = resolve_sida_locked_place("โครงการศูนย์เรียนรู้การเพิ่มประสิทธิภาพการผลิตสินค้าเกษตร", "", "หนองตาดใหญ่", 0, &[]).unwrap();
        assert!(spk.location_raw == "หมู่ 4 ตำบลหนองตาดใหญ่" || spk.location_raw == "หมู่ 5 ตำบลหนองตาดใหญ่");
    }

    #[test]
    fn test_sida_big_plot_all_tambons() {
        let sm = resolve_sida_locked_place("เกษตรแปลงใหญ่", "", "สามเมือง", 0, &[]).unwrap();
        assert_eq!(sm.location_raw, "หมู่ 3 ตำบลสามเมือง");
        let pt = resolve_sida_locked_place("เกษตรแปลงใหญ่", "", "โพนทอง", 0, &[]).unwrap();
        assert!(pt.location_raw == "หมู่ 4 ตำบลโพนทอง" || pt.location_raw == "หมู่ 10 ตำบลโพนทอง");
    }
}
