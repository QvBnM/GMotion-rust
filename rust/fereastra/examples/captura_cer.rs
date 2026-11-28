//! Scrie cerul si sfera in PNG, ca sa se poata pune langa macheta din
//! `cercetare/machete/tema-spatiala/`.
//!
//!   cargo run -p gmotion-fereastra --example captura_cer -- /tmp 1440 900
//!
//! Fara argumente: directorul temporar al sistemului, 1440x900.

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = a
        .get(1)
        .cloned()
        .unwrap_or_else(|| std::env::temp_dir().display().to_string());
    let lat: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1440);
    let inalt: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(900);

    // si cele doua una peste alta, ca sfera se judeca numai pe cer, nu pe alb
    let marca = {
        let (l, i) = (520u32, 360u32);
        let c = gmotion_fereastra::cer::cer(l, i).to_rgba8().unwrap();
        let s = gmotion_fereastra::cer::sfera(260, 0.09).to_rgba8().unwrap();
        let mut p = c.as_bytes().to_vec();
        let (sx, sy) = ((l - s.width()) / 2, (i - s.height()) / 2);
        for y in 0..s.height() {
            for x in 0..s.width() {
                let k = ((y * s.width() + x) * 4) as usize;
                let a = s.as_bytes()[k + 3] as u32;
                if a == 0 {
                    continue;
                }
                let d = (((y + sy) * l + x + sx) * 4) as usize;
                for ch in 0..3 {
                    let v = p[d + ch] as u32 + (s.as_bytes()[k + ch] as u32 * a / 255);
                    p[d + ch] = v.min(255) as u8;
                }
            }
        }
        (p, l, i)
    };
    image::save_buffer(
        std::path::Path::new(&dir).join("marca.png"),
        &marca.0,
        marca.1,
        marca.2,
        image::ColorType::Rgba8,
    )
    .expect("PNG-ul se scrie");

    for (nume, img) in [
        ("cer.png", gmotion_fereastra::cer::cer(lat, inalt)),
        ("sfera.png", gmotion_fereastra::cer::sfera(360, 0.09)),
    ] {
        let r = img.to_rgba8().expect("imaginea are pixeli");
        let cale = std::path::Path::new(&dir).join(nume);
        image::save_buffer(
            &cale,
            r.as_bytes(),
            r.width(),
            r.height(),
            image::ColorType::Rgba8,
        )
        .expect("PNG-ul se scrie");
        println!("{} {}x{}", cale.display(), r.width(), r.height());
    }
}
