//! Great-circle bearing and distance to the Kaaba.
pub struct Qibla {
    pub bearing: f64,
    pub distance_km: f64,
    pub cardinal: &'static str,
}

const KAABA_LAT: f64 = 21.422487;
const KAABA_LON: f64 = 39.826206;
const EARTH_KM: f64 = 6371.0088;
const DIRS: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];

pub fn compute(lat: f64, lon: f64) -> Qibla {
    let p1 = lat.to_radians();
    let p2 = KAABA_LAT.to_radians();
    let dl = (KAABA_LON - lon).to_radians();
    let y = dl.sin();
    let x = p1.cos() * p2.tan() - p1.sin() * dl.cos();
    let bearing = (y.atan2(x).to_degrees() + 360.0) % 360.0;

    let dp = p2 - p1;
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).max(0.0).sqrt());

    let idx = ((bearing / 22.5).round() as usize) % 16;
    Qibla { bearing: (bearing * 10.0).round() / 10.0, distance_km: (EARTH_KM * c).round(), cardinal: DIRS[idx] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rabat_faces_south_east() {
        let q = compute(34.0209, -6.8416);
        assert!((q.bearing - 95.0).abs() < 3.0, "{}", q.bearing);
        assert!((q.distance_km - 4_700.0).abs() < 400.0);
    }
}
