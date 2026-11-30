//! Offline astronomical prayer times (NOAA / Meeus low-precision solar position).
use crate::hijri;
use crate::model::*;
use crate::time::Date;

struct Params {
    fajr: f64,
    isha: f64,
    isha_fixed_min: Option<f64>,
    dhuhr_extra_min: f64,
    maghrib_extra_min: f64,
}

fn params(m: Method) -> Params {
    let p = |fajr, isha, fixed: Option<f64>, dh, mg| Params { fajr, isha, isha_fixed_min: fixed, dhuhr_extra_min: dh, maghrib_extra_min: mg };
    match m {
        Method::MoroccoHabous => p(19.0, 17.0, None, 5.0, 4.0),
        Method::MuslimWorldLeague => p(18.0, 17.0, None, 1.0, 0.0),
        Method::Isna => p(15.0, 15.0, None, 1.0, 0.0),
        Method::UmmAlQura => p(18.5, 0.0, Some(90.0), 1.0, 0.0),
        Method::Egyptian => p(19.5, 17.5, None, 1.0, 0.0),
        Method::Karachi => p(18.0, 18.0, None, 1.0, 0.0),
        Method::GulfRegion => p(19.5, 0.0, Some(90.0), 1.0, 0.0),
        Method::Kuwait => p(18.0, 17.5, None, 1.0, 0.0),
        Method::Qatar => p(18.0, 0.0, Some(90.0), 1.0, 0.0),
        Method::SingaporeMuis => p(20.0, 18.0, None, 1.0, 0.0),
        Method::UoifFrance => p(12.0, 12.0, None, 1.0, 0.0),
        Method::DiyanetTurkey => p(18.0, 17.0, None, 5.0, 2.0),
        Method::MoonsightingCommittee => p(18.0, 18.0, None, 5.0, 3.0),
        Method::Dubai => p(18.2, 18.2, None, 3.0, 3.0),
    }
}

fn rad(d: f64) -> f64 { d.to_radians() }
fn deg(r: f64) -> f64 { r.to_degrees() }
fn fix(a: f64, n: f64) -> f64 { let x = a - n * (a / n).floor(); if x < 0.0 { x + n } else { x } }

fn julian_day(y: i32, m: u8, d: u8) -> f64 {
    let (mut y, mut m) = (y, m as i32);
    if m <= 2 { y -= 1; m += 12; }
    let a = y / 100;
    let b = 2 - a + a / 4;
    (365.25 * (y + 4716) as f64).floor() + (30.6001 * (m + 1) as f64).floor() + d as f64 + b as f64 - 1524.5
}

/// (declination in degrees, equation of time in hours)
fn solar(jd: f64) -> (f64, f64) {
    let d = jd - 2_451_545.0;
    let g = fix(357.529 + 0.985_600_28 * d, 360.0);
    let q = fix(280.459 + 0.985_647_36 * d, 360.0);
    let l = fix(q + 1.915 * rad(g).sin() + 0.020 * rad(2.0 * g).sin(), 360.0);
    let e = 23.439 - 0.000_000_36 * d;
    let ra = fix(deg((rad(e).cos() * rad(l).sin()).atan2(rad(l).cos())) / 15.0, 24.0);
    let decl = deg((rad(e).sin() * rad(l).sin()).asin());
    let mut eq = q / 15.0 - ra;
    if eq > 12.0 { eq -= 24.0; }
    if eq < -12.0 { eq += 24.0; }
    (decl, eq)
}

fn angle_offset(lat: f64, decl: f64, alt: f64) -> f64 {
    let num = rad(alt).sin() - rad(lat).sin() * rad(decl).sin();
    let den = rad(lat).cos() * rad(decl).cos();
    deg((num / den).clamp(-1.0, 1.0).acos()) / 15.0
}

fn angle_offset_safe(lat: f64, decl: f64, alt: f64, fallback: f64) -> f64 {
    let num = rad(alt).sin() - rad(lat).sin() * rad(decl).sin();
    let den = rad(lat).cos() * rad(decl).cos();
    let ratio = num / den;
    let sun = angle_offset(lat, decl, -0.833);
    if !(-1.0..=1.0).contains(&ratio) || lat.abs() >= 48.5 {
        if (-1.0..=1.0).contains(&ratio) {
            return (deg(ratio.acos()) / 15.0).min(sun + fallback);
        }
        return sun + fallback;
    }
    deg(ratio.acos()) / 15.0
}

fn to_minutes(hours: f64) -> u16 {
    let n = fix(hours + 0.5 / 60.0, 24.0);
    let h = n.floor();
    let m = ((n - h) * 60.0).floor();
    (h.clamp(0.0, 23.0) as u16) * 60 + m.clamp(0.0, 59.0) as u16
}

/// UTC offset in hours for the location on a date.
/// Morocco follows the PC clock: legal time changes by decree (UTC+0 or UTC+1) and Windows
/// ships the current rule as "Morocco Standard Time". Fall back to UTC+0 when unknown.
fn utc_offset_hours(loc: &Location, _hijri_month: u8, pc_offset_min: Option<i32>) -> f64 {
    if loc.morocco {
        return pc_offset_min.map(|m| m as f64 / 60.0).unwrap_or(0.0);
    }
    if let Some(m) = loc.utc_min { return m as f64 / 60.0; }
    if let Some(m) = pc_offset_min { return m as f64 / 60.0; }
    (loc.lon / 15.0).round()
}

pub fn calculate_day(date: Date, loc: &Location, pc_offset_min: Option<i32>) -> Day {
    let hijri = hijri::from_gregorian(date, if loc.morocco { -1 } else { 0 });
    let tz = utc_offset_hours(loc, hijri.month, pc_offset_min);
    let mp = params(loc.method);
    let (lat, lon) = (loc.lat, loc.lon);

    let jd = julian_day(date.y, date.m, date.d) - lon / (15.0 * 24.0);
    let (decl, eq) = solar(jd + 0.5);
    let transit = 12.0 + tz - lon / 15.0 - eq;

    let sun = angle_offset(lat, decl, -0.833);
    let sunrise = transit - sun;
    let sunset = transit + sun;
    let night = 24.0 - (sunset - sunrise);

    let fajr = transit - angle_offset_safe(lat, decl, -mp.fajr, night * (mp.fajr / 60.0));
    let dhuhr = transit + mp.dhuhr_extra_min / 60.0;
    let maghrib = sunset + mp.maghrib_extra_min / 60.0;

    let shadow = if loc.asr_hanafi { 2.0 } else { 1.0 };
    let asr_alt = deg((1.0 / (shadow + rad((lat - decl).abs()).tan())).atan());
    let asr = transit + angle_offset(lat, decl, asr_alt);

    let isha = match mp.isha_fixed_min {
        Some(mut mins) => {
            if loc.method == Method::UmmAlQura && hijri.month == 9 { mins = 120.0; }
            maghrib + mins / 60.0
        }
        None => transit + angle_offset_safe(lat, decl, -mp.isha, night * (mp.isha / 60.0)),
    };

    let day = Day {
        date,
        t: [to_minutes(fajr), to_minutes(sunrise), to_minutes(dhuhr), to_minutes(asr), to_minutes(maghrib), to_minutes(isha)],
        hijri,
        source: Source::Offline,
    };
    day.with_offsets(&loc.offsets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn casablanca_is_sane() {
        let loc = Location::default();
        let d = calculate_day(Date::new(2026, 6, 21), &loc, None);
        // Order of the day is monotonic and sunrise is early on the summer solstice.
        for w in d.t.windows(2) { assert!(w[0] < w[1], "{:?}", d.t); }
        assert!(d.t[1] > 5 * 60 && d.t[1] < 7 * 60 + 30, "sunrise {:?}", d.t);
        assert!(d.t[4] > 19 * 60 && d.t[4] < 21 * 60 + 30, "maghrib {:?}", d.t);
    }

    #[test]
    fn mecca_umm_al_qura_isha_is_90_after_maghrib() {
        let loc = Location { morocco: false, name: "Makkah".into(), lat: 21.4225, lon: 39.8262, utc_min: Some(180), method: Method::UmmAlQura, ..Location::default() };
        let d = calculate_day(Date::new(2026, 1, 10), &loc, None);
        assert_eq!(d.t[5] as i32 - d.t[4] as i32, 90);
        // Ramadan adds 30 minutes.
        let r = calculate_day(Date::new(2026, 3, 1), &loc, None);
        assert_eq!(r.t[5] as i32 - r.t[4] as i32, 120);
    }

    #[test]
    fn hanafi_asr_is_later() {
        let std = Location::default();
        let han = Location { asr_hanafi: true, ..Location::default() };
        let date = Date::new(2026, 5, 10);
        assert!(calculate_day(date, &han, None).t[3] > calculate_day(date, &std, None).t[3]);
    }
}
