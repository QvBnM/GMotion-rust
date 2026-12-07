//! Fotografiaza panoul de instalare a versiunii noi, peste ecranul de
//! conectare. E singurul fel in care se poate vedea fara o actualizare
//! adevarata: panoul se aprinde din globalul `Actualizare`, pe care aici il
//! punem de mana.
//!
//!   cargo run --release -p gmotion-fereastra --example captura_actualizare -- \
//!       iesire.png [--tema luminos] [--limba en]
use std::rc::Rc;

use gmotion_fereastra::{aplica_tema, FereastraConectare};
use slint::platform::software_renderer::{
    MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType, TargetPixel,
};
use slint::ComponentHandle;

struct Platforma(Rc<MinimalSoftwareWindow>);
impl slint::platform::Platform for Platforma {
    fn create_window_adapter(
        &self,
    ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn scrie(fereastra: &MinimalSoftwareWindow, w: u32, h: u32, cale: &str) {
    let mut buf = vec![PremultipliedRgbaColor::background(); (w * h) as usize];
    fereastra.draw_if_needed(|rd| {
        rd.render(&mut buf, w as usize);
    });
    let mut img = image::RgbaImage::new(w, h);
    for (i, p) in buf.iter().enumerate() {
        img.put_pixel(
            i as u32 % w,
            i as u32 / w,
            image::Rgba([p.red, p.green, p.blue, p.alpha]),
        );
    }
    img.save(cale).expect("PNG-ul nu se scrie");
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 2 {
        eprintln!("folosire: captura_actualizare iesire.png [--tema T] [--limba L]");
        std::process::exit(2);
    }
    let dupa = |f: &str| a.iter().position(|x| x == f).and_then(|i| a.get(i + 1));
    let limba = dupa("--limba")
        .and_then(|n| gmotion_fereastra::texte::Limba::din_nume(n))
        .unwrap_or_default();
    let tema = dupa("--tema")
        .and_then(|n| gmotion_fereastra::Mod::din_nume(n))
        .unwrap_or_default();

    let (w, h) = (1440, 900);
    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let ui = FereastraConectare::new().expect("fereastra");
    aplica_tema(&ui, tema);
    gmotion_fereastra::aplica_limba(&ui, limba);
    let ap = gmotion_fereastra::AreAplicatie::aplicatie(&ui);
    let g = ap.global::<gmotion_fereastra::Actualizare>();
    g.set_lucreaza(true);
    g.set_instaleaza(true);
    g.set_pas("gmotion-ui.exe  1/4".into());
    g.set_progres(0.25);
    ui.show().expect("se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));
    scrie(&fereastra, w, h, &a[1]);
    ui.hide().expect("se ascunde");
}
