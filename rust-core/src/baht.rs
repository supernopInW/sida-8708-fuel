/// แปลงจำนวนเงิน (หน่วยสตางค์ หรือ บาทแบบ f64) เป็นคำอ่านภาษาไทยมาตรฐานราชการ (แบบ 8708 / บก.111)
pub fn to_thai_baht_text(amount: f64) -> String {
    if !amount.is_finite() || amount <= 0.0 {
        return "ศูนย์บาทถ้วน".to_string();
    }
    let total_satang = (amount * 100.0).round() as u64;
    let baht = total_satang / 100;
    let satang = total_satang % 100;

    let mut out = String::new();
    if baht > 0 {
        out.push_str(&read_thai_int(baht));
        out.push_str("บาท");
    }
    if satang == 0 {
        if baht == 0 {
            return "ศูนย์บาทถ้วน".to_string();
        }
        out.push_str("ถ้วน");
    } else {
        out.push_str(&read_thai_int(satang));
        out.push_str("สตางค์");
    }
    out
}

fn read_thai_int(n: u64) -> String {
    if n == 0 {
        return "ศูนย์".to_string();
    }
    if n >= 1_000_000 {
        let high = n / 1_000_000;
        let low = n % 1_000_000;
        let mut s = read_thai_int(high);
        s.push_str("ล้าน");
        if low > 0 {
            s.push_str(&read_thai_under_million(low, true));
        }
        return s;
    }
    read_thai_under_million(n, false)
}

fn read_thai_under_million(n: u64, has_higher: bool) -> String {
    const DIGITS: [&str; 10] = [
        "", "หนึ่ง", "สอง", "สาม", "สี่", "ห้า", "หก", "เจ็ด", "แปด", "เก้า",
    ];
    const POSITIONS: [&str; 6] = ["", "สิบ", "ร้อย", "พัน", "หมื่น", "แสน"];

    let s_num = n.to_string();
    let bytes = s_num.as_bytes();
    let len = bytes.len();
    let mut out = String::new();

    for (i, &b) in bytes.iter().enumerate() {
        let d = (b - b'0') as usize;
        let pos = len - 1 - i;
        if d == 0 {
            continue;
        }
        if pos == 0 && d == 1 && (len > 1 || has_higher) {
            out.push_str("เอ็ด");
        } else if pos == 1 && d == 2 {
            out.push_str("ยี่สิบ");
        } else if pos == 1 && d == 1 {
            out.push_str("สิบ");
        } else {
            out.push_str(DIGITS[d]);
            out.push_str(POSITIONS[pos]);
        }
    }
    out
}

/// กฎการคำนวณค่าน้ำมันเชื้อเพลิง (แบบ 8708): ปัดเศษระยะทางลงเสมอ (Math.floor) แล้วคูณอัตราบาท/กม.
pub fn calc_fuel_amount(km: f64, rate: f64) -> f64 {
    if !km.is_finite() || !rate.is_finite() || km <= 0.0 || rate <= 0.0 {
        return 0.0;
    }
    km.floor() * rate
}

/// คำนวณเบี้ยเลี้ยงพร้อมเพดานงบประมาณ (ถ้ามี)
pub fn calc_allowance(days: f64, rate: f64, cap: f64) -> f64 {
    if !days.is_finite() || !rate.is_finite() || days <= 0.0 || rate <= 0.0 {
        return 0.0;
    }
    let raw = (days * rate * 100.0).round() / 100.0;
    if cap.is_finite() && cap >= 0.0 && raw > cap {
        cap
    } else {
        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thai_baht_text() {
        assert_eq!(to_thai_baht_text(0.0), "ศูนย์บาทถ้วน");
        assert_eq!(to_thai_baht_text(1.0), "หนึ่งบาทถ้วน");
        assert_eq!(to_thai_baht_text(11.0), "สิบเอ็ดบาทถ้วน");
        assert_eq!(to_thai_baht_text(21.0), "ยี่สิบเอ็ดบาทถ้วน");
        assert_eq!(to_thai_baht_text(121.0), "หนึ่งร้อยยี่สิบเอ็ดบาทถ้วน");
        assert_eq!(to_thai_baht_text(251.50), "สองร้อยห้าสิบเอ็ดบาทห้าสิบสตางค์");
        assert_eq!(to_thai_baht_text(1440.0), "หนึ่งพันสี่ร้อยสี่สิบบาทถ้วน");
        assert_eq!(to_thai_baht_text(1_000_001.0), "หนึ่งล้านเอ็ดบาทถ้วน");
    }

    #[test]
    fn test_calc_fuel_floor_km() {
        assert_eq!(calc_fuel_amount(19.8, 4.0), 76.0);
        assert_eq!(calc_fuel_amount(10.9, 4.0), 40.0);
        assert_eq!(calc_fuel_amount(0.0, 4.0), 0.0);
    }

    #[test]
    fn test_calc_allowance() {
        assert_eq!(calc_allowance(5.0, 240.0, -1.0), 1200.0);
        assert_eq!(calc_allowance(5.0, 240.0, 960.0), 960.0);
    }
}
