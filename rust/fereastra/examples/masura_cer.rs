//! Cat costa un cadru al intrarii, in randare software, cap la cap.
//!
//! Intrarea D o deseneaza Rust (`intro::cadru`), iar Slint pune peste ea
//! doar textele. Cifra care conteaza e suma: imaginea plus randarea Slint,
//! la fiecare cadru din poveste. Peste 16 ms media, animatia sacadeaza.
//!
//!   cargo run --release -p gmotion-fereastra --example masura_cer [-- 1920 1080]
use std::rc::Rc;
use std::time::Instant;

use gmotion_fereastra::{aplica_tema, intro, FereastraIntrare};
use slint::platform::software_renderer::{
    MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType, TargetPixel,
};

struct Platforma(Rc<MinimalSoftwareWindow>);
impl slint::platform::Platform for Platforma {
    fn create_window_adapter(
        &self,
    ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn main() {
    let a: Vec<u32> = std::env::args()
        .skip(1)
        .filter_map(|x| x.parse().ok())
        .collect();
    let (w, h) = (
        a.first().copied().unwrap_or(1920),
        a.get(1).copied().unwrap_or(1080),
    );

    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let ui = FereastraIntrare::new().expect("ecranul nu se creeaza");
    aplica_tema(&ui, gmotion_fereastra::Mod::default());
    gmotion_fereastra::aplica_limba(&ui, Default::default());
    ui.set_activ(true);
    ui.show().expect("ecranul nu se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));

    let mut buf = vec![PremultipliedRgbaColor::background(); (w * h) as usize];
    let (mut imagine, mut slint_ms) = (Vec::new(), Vec::new());
    let mut t = 0.0f32;
    while t < intro::T_APLICATIE {
        let p = Instant::now();
        let c = intro::cadru(t, w as f32, h as f32, 1.0);
        imagine.push(p.elapsed().as_secs_f64() * 1000.0);
        ui.set_cadru(c.imagine);
        ui.set_scara(c.texte.scara);
        ui.set_x0(c.texte.x0);
        ui.set_y0(c.texte.y0);
        ui.set_alfa(c.texte.alfa);
        ui.set_tagline(c.texte.tagline);
        ui.set_stare(c.texte.stare);
        let p = Instant::now();
        fereastra.request_redraw();
        fereastra.draw_if_needed(|r| {
            r.render(&mut buf, w as usize);
        });
        slint_ms.push(p.elapsed().as_secs_f64() * 1000.0);
        t += 0.1;
    }
    println!("intrare {w}x{h}, randare software, profilul de compilare curent");
    println!("{:<18} {:>8} {:>8} {:>8}", "parte", "mediu", "p95", "maxim");
    for (nume, mut v) in [("imaginea (Rust)", imagine), ("textele (Slint)", slint_ms)] {
        // primul cadru face fondul: se raporteaza separat
        let primul = v.remove(0);
        v.sort_by(f64::total_cmp);
        let n = v.len();
        let mediu = v.iter().sum::<f64>() / n as f64;
        println!(
            "{nume:<18} {mediu:>7.1}  {:>7.1}  {:>7.1}   (primul cadru {primul:.1})",
            v[n * 95 / 100],
            v[n - 1]
        );
    }
}
