//! Cat costa cerul pe fiecare cadru, in randare software.
//!
//! Primul criteriu al etapei 34: cifra decide varianta, nu invers. Masoara
//! acelasi ecran de meniu in trei feluri:
//!
//!   1. fara cer        — doar fondul plin, ca pe ecranele de lucru
//!   2. cer ca imagine  — o imagine facuta o data si desenata la fiecare cadru
//!   3. cer refacut     — imaginea se genereaza din nou inaintea fiecarui cadru
//!
//! A treia nu e o varianta de folosit, e martorul: arata cat ar costa un cer
//! care se misca.
//!
//!   cargo run --release -p gmotion-fereastra --example masura_cer [-- 1920 1080]
use std::rc::Rc;
use std::time::Instant;

use gmotion_fereastra::{aplica_tema, CategorieMeniuUi, FereastraIntrare};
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

fn categorii() -> slint::ModelRc<CategorieMeniuUi> {
    let v: Vec<CategorieMeniuUi> = (1..=4)
        .map(|i| CategorieMeniuUi {
            tasta: i.to_string().into(),
            titlu: "Categorie de proba".into(),
            descriere: "o descriere de aceeasi lungime".into(),
            insigna: if i == 1 {
                "ACUM".into()
            } else {
                "IN CURAND".into()
            },
            acum: i == 1,
        })
        .collect();
    slint::ModelRc::new(slint::VecModel::from(v))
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
    ui.set_categorii(categorii());
    ui.set_sfera(gmotion_fereastra::cer::sfera(120, 0.09));
    ui.show().expect("ecranul nu se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));

    let mut buf = vec![PremultipliedRgbaColor::background(); (w * h) as usize];
    let mut cadru = || {
        let t = Instant::now();
        fereastra.request_redraw();
        fereastra.draw_if_needed(|r| {
            r.render(&mut buf, w as usize);
        });
        t.elapsed().as_secs_f64() * 1000.0
    };

    // cat tine facerea cerului, o singura data
    let t = Instant::now();
    let imaginea = gmotion_fereastra::cer::cer(w, h);
    let facerea = t.elapsed().as_secs_f64() * 1000.0;

    println!("meniu {w}x{h}, randare software, profilul de compilare curent");
    println!("facerea cerului (o data, la pornire si la redimensionare): {facerea:.1} ms");
    println!();
    println!(
        "{:<22} {:>9} {:>9} {:>9}",
        "varianta", "mediu", "p95", "maxim"
    );

    for varianta in 0..3 {
        match varianta {
            0 => ui.set_cer(slint::Image::default()),
            _ => ui.set_cer(imaginea.clone()),
        }
        // doua cadre de incalzire: primul deseneaza tot, inclusiv fonturile
        cadru();
        cadru();
        let n = 40;
        let mut v: Vec<f64> = Vec::with_capacity(n);
        for _ in 0..n {
            if varianta == 2 {
                ui.set_cer(gmotion_fereastra::cer::cer(w, h));
            }
            // fara o schimbare, Slint nu are ce redesena
            ui.set_ales((ui.get_ales() + 1) % 4);
            v.push(cadru());
        }
        v.sort_by(f64::total_cmp);
        let mediu = v.iter().sum::<f64>() / n as f64;
        let nume = ["fara cer", "cer ca imagine", "cer refacut la cadru"][varianta];
        println!(
            "{nume:<22} {mediu:>8.1}  {:>8.1}  {:>8.1}",
            v[n * 95 / 100],
            v[n - 1]
        );
    }
}
