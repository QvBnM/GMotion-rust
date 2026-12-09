//! Randeaza cadre din intro-ul D (`fereastra::intro`) in PNG si masoara cat
//! costa fiecare: doar imaginea desenata in Rust, fara textele scrise de
//! fereastra (pe acelea le arata `gmotion-app --example captura_intrare`).
//!
//! ```text
//! cargo run --release -p gmotion-fereastra --example cadre_intro -- \
//!     <director> [--latime 1440] [--inaltime 900] [--dpi 1] [--t 1.0,4.0,...]
//! ```
//! Cu `--masoara N` deseneaza N cadre la rand, peste toata animatia, si
//! scrie timpul mediu si cel mai rau, in milisecunde.

use gmotion_fereastra::intro;

fn argument(nume: &str) -> Option<String> {
    let a: Vec<String> = std::env::args().collect();
    a.iter()
        .position(|x| x == nume)
        .and_then(|i| a.get(i + 1))
        .cloned()
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .filter(|s| !s.starts_with("--"))
        .unwrap_or_else(|| ".".into());
    std::fs::create_dir_all(&dir).expect("director");
    let lat: f32 = argument("--latime")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1440.0);
    let inalt: f32 = argument("--inaltime")
        .and_then(|s| s.parse().ok())
        .unwrap_or(900.0);
    let dpi: f32 = argument("--dpi")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.0);
    if let Some(n) = argument("--masoara").and_then(|s| s.parse::<usize>().ok()) {
        // primul cadru face si fundalul (o data pe marime): separat
        let t0 = std::time::Instant::now();
        let _ = intro::cadru(0.5, lat, inalt, dpi);
        eprintln!(
            "primul cadru (cu fundalul): {:.1} ms",
            t0.elapsed().as_secs_f64() * 1e3
        );
        let (mut tot, mut max, mut tmax) = (0.0f64, 0.0f64, 0.0f32);
        for i in 0..n {
            let t = i as f32 / n as f32 * intro::T_APLICATIE;
            let t0 = std::time::Instant::now();
            let _ = intro::cadru(t, lat, inalt, dpi);
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            tot += ms;
            if ms > max {
                max = ms;
                tmax = t;
            }
        }
        println!(
            "{} cadre, {}x{} la {}: medie {:.1} ms, cel mai rau {:.1} ms (t = {:.2} s)",
            n,
            lat,
            inalt,
            dpi,
            tot / n as f64,
            max,
            tmax
        );
        return;
    }
    let tt: Vec<f32> = argument("--t")
        .unwrap_or_else(|| "1.0,2.2,3.0,4.0,5.6,7.0,8.4,9.2,10.0,10.9,11.6,12.4,13.4,13.9".into())
        .split(',')
        .filter_map(|s| s.parse().ok())
        .collect();
    for t in tt {
        let c = intro::cadru(t, lat, inalt, dpi);
        let b = c.imagine.to_rgba8().expect("rgba");
        let nume = format!("intro-{:05.2}.png", t);
        image::save_buffer(
            std::path::Path::new(&dir).join(&nume),
            b.as_bytes(),
            b.width(),
            b.height(),
            image::ColorType::Rgba8,
        )
        .expect("png");
        println!("{nume}");
    }
}
