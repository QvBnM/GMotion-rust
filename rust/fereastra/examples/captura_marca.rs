//! Randeaza marca D (nucleul si sfera noua din `fereastra::marca`) pe dala
//! bleumarin, in PNG, ca sa se poata pune langa macheta din
//! `cercetare/machete/logo-d/`. Fara fereastra: doar imaginile.
//!
//! ```text
//! cargo run -p gmotion-fereastra --example captura_marca -- <director>
//! ```

use gmotion_fereastra::marca::{nucleu, sfera_noua, Poza, T_REPAUS};

fn pune_peste(fond: &mut [u8], lat: u32, img: &slint::Image, x0: i32, y0: i32) {
    let b = img.to_rgba8().expect("imagine rgba");
    let (w, h) = (b.width() as i32, b.height() as i32);
    let s = b.as_bytes();
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x0 + x, y0 + y);
            if fx < 0 || fy < 0 || fx >= lat as i32 || fy as usize * lat as usize * 4 >= fond.len()
            {
                continue;
            }
            let i = ((y * w + x) * 4) as usize;
            let j = (fy as usize * lat as usize + fx as usize) * 4;
            let a = s[i + 3] as f32 / 255.0;
            for k in 0..3 {
                fond[j + k] = (s[i + k] as f32 * a + fond[j + k] as f32 * (1.0 - a)) as u8;
            }
        }
    }
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    std::fs::create_dir_all(&dir).expect("director");
    // de trei ori marimea din bara: nucleul pe dala de 38 px, sfera de 26 px
    let z = 3u32;
    let (lat, inalt) = (8 * 38 * z, 38 * z);
    let mut fond = vec![0u8; (lat * inalt * 4) as usize];
    for p in fond.chunks_mut(4) {
        p.copy_from_slice(&[0x0d, 0x13, 0x24, 255]);
    }
    for (i, t) in [T_REPAUS, 3.0, 4.5, 6.0, 7.5, 9.0].iter().enumerate() {
        let n = nucleu(38 * z, Poza::la(*t), true, true);
        pune_peste(&mut fond, lat, &n, (i as u32 * 38 * z) as i32, 0);
    }
    let n = nucleu(38 * z, Poza::la(T_REPAUS), true, false);
    pune_peste(&mut fond, lat, &n, (6 * 38 * z) as i32, 0);
    let s = sfera_noua(26 * z, 0.0);
    pune_peste(
        &mut fond,
        lat,
        &s,
        (7 * 38 * z + 6 * z) as i32,
        (6 * z) as i32,
    );
    image::save_buffer(
        std::path::Path::new(&dir).join("marca-d.png"),
        &fond,
        lat,
        inalt,
        image::ColorType::Rgba8,
    )
    .expect("png");
    let t = std::time::Instant::now();
    for i in 0..30 {
        let _ = nucleu(38 * z, Poza::la(i as f32 * 0.033), true, true);
    }
    println!(
        "nucleu {}px: {:.2} ms/cadru",
        38 * z,
        t.elapsed().as_secs_f64() * 1000.0 / 30.0
    );
}
