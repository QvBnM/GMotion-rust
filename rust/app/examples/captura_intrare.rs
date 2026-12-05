//! Randeaza meniul si un ecran „in curand" in PNG, fara ecran fizic, ca sa
//! se poata pune langa macheta din `cercetare/machete/tema-spatiala/`.
//!
//!   cargo run --release -p gmotion-app --example captura_meniu -- \
//!       /tmp [--latime 1440] [--inaltime 900] [--limba ro|en] [--tema intunecat|luminos]
//!       [--film <secunde>]
//!
//! `--film` scrie in plus `film-NN.png`, cate un cadru la 500 ms, atatea
//! secunde cate i se cer: asa se vede daca animatiile ambientale chiar se
//! misca. Ceasul animatiilor e cel adevarat, deci filmul tine exact atat.
//!
//! Categoriile vin pe acelasi drum ca in aplicatie (`meniu::Meniu` pornit de
//! la numele modulelor inregistrate): o captura care si-ar construi singura
//! randurile ar putea arata altceva decat aplicatia.
use std::rc::Rc;

use gmotion_app::meniu::Meniu;
use gmotion_fereastra::{
    aplica_tema, AreAplicatie, CategorieMeniuUi, FereastraCurand, FereastraIntrare,
};
use gmotion_modul_diff_obiecte as modul;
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

fn argument(nume: &str) -> Option<String> {
    let a: Vec<String> = std::env::args().collect();
    a.iter()
        .position(|x| x == nume)
        .and_then(|i| a.get(i + 1))
        .cloned()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = a
        .get(1)
        .filter(|s| !s.starts_with("--"))
        .cloned()
        .unwrap_or_else(|| std::env::temp_dir().display().to_string());
    let w: u32 = argument("--latime")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1440);
    let h: u32 = argument("--inaltime")
        .and_then(|s| s.parse().ok())
        .unwrap_or(900);
    let limba = match argument("--limba").as_deref() {
        Some("en") => gmotion_core::Limba::Engleza,
        _ => gmotion_core::Limba::Romana,
    };
    let tema = match argument("--tema").as_deref() {
        Some("luminos") => gmotion_fereastra::Mod::Luminos,
        _ => gmotion_fereastra::Mod::Intunecat,
    };

    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let m = FereastraIntrare::new().expect("meniul nu se creeaza");
    let c = FereastraCurand::din(m.aplicatie());
    aplica_tema(&m, tema);
    gmotion_fereastra::aplica_limba(&m, limba);
    m.show().expect("meniul nu se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));

    let cer = gmotion_fereastra::cer::cer(w, h);
    m.set_cer(cer.clone());
    c.set_cer(cer);
    m.set_sfera(gmotion_fereastra::cer::sfera(160, 0.09));
    m.set_praf(gmotion_fereastra::cer::praf_derivant(w, h));
    m.set_stea(gmotion_fereastra::cer::stea(210));
    // capturile arata meniul asa cum il vede cineva care se uita la el:
    // straturile care se misca exista doar cat meniul e activ
    m.set_activ(true);

    let meniu = Meniu::nou(&[modul::NUME]);
    let randuri: Vec<CategorieMeniuUi> = meniu
        .categorii()
        .iter()
        .enumerate()
        .map(|(i, cat)| {
            let t = cat.texte(limba);
            CategorieMeniuUi {
                tasta: (i + 1).to_string().into(),
                titlu: t.titlu.into(),
                descriere: t.descriere.into(),
                insigna: gmotion_fereastra::texte::insigna_categorie(cat.disponibila, limba).into(),
                acum: cat.disponibila,
            }
        })
        .collect();
    m.set_categorii(slint::ModelRc::new(slint::VecModel::from(randuri)));

    // ecranul „in curand" al celei de-a doua categorii
    let viitoare = &meniu.categorii()[1];
    let t = viitoare.texte(limba);
    c.set_nume(t.titlu.into());
    c.set_explicatie(t.explicatie.into());
    c.set_insigna(gmotion_fereastra::texte::insigna_categorie(false, limba).into());

    let mut buf = vec![PremultipliedRgbaColor::background(); (w * h) as usize];
    let scrie = |buf: &[PremultipliedRgbaColor], nume: &str| {
        let pixeli: Vec<u8> = buf
            .iter()
            .flat_map(|p| {
                let a = p.alpha.max(1) as u32;
                [
                    (p.red as u32 * 255 / a).min(255) as u8,
                    (p.green as u32 * 255 / a).min(255) as u8,
                    (p.blue as u32 * 255 / a).min(255) as u8,
                    p.alpha,
                ]
            })
            .collect();
        let cale = std::path::Path::new(&dir).join(nume);
        image::save_buffer(&cale, &pixeli, w, h, image::ColorType::Rgba8).expect("PNG-ul se scrie");
        println!("{} {w}x{h}", cale.display());
    };
    for (nume, ecran, intrare) in [
        ("intrare.png", FereastraIntrare::ECRAN, true),
        ("meniu.png", FereastraIntrare::ECRAN, false),
        ("curand.png", FereastraCurand::ECRAN, false),
    ] {
        m.set_intrare(intrare);
        if intrare {
            // al treilea pas din cinci, ca bara sa aiba ce arata
            m.set_progres(0.6);
            m.set_pas(
                format!(
                    "{}  \u{00b7}  4 ms",
                    gmotion_fereastra::texte::pas_pornire("sesiuni", limba)
                )
                .into(),
            );
        }
        m.aplicatie().set_ecran(ecran);
        // animatiile merg pe ceasul adevarat: fara pauze intre cadre,
        // captura ar prinde marca inca in drum spre locul ei (620 ms)
        for _ in 0..16 {
            // fara asta, animatiile nu avanseaza: bucla de evenimente a
            // Slint nu ruleaza, deci ceasul lor trebuie batut de mana
            slint::platform::update_timers_and_animations();
            fereastra.request_redraw();
            fereastra.draw_if_needed(|r| {
                r.render(&mut buf, w as usize);
            });
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
        scrie(&buf, nume);
    }

    // bara laterala, pe un ecran de lucru: aceleasi categorii, la indemana
    // dupa ce ai intrat in aplicatie
    m.aplicatie().set_categorii_bara(m.get_categorii());
    m.aplicatie().set_categorie_activa(0);
    m.aplicatie().set_sfera_bara(m.get_sfera());
    m.aplicatie().set_ecran(0);
    for _ in 0..4 {
        slint::platform::update_timers_and_animations();
        fereastra.request_redraw();
        fereastra.draw_if_needed(|r| {
            r.render(&mut buf, w as usize);
        });
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    scrie(&buf, "bara.png");

    // filmul: meniul, cadru la fiecare 500 ms
    if let Some(sec) = argument("--film").and_then(|s| s.parse::<u32>().ok()) {
        m.set_intrare(false);
        m.aplicatie().set_ecran(FereastraIntrare::ECRAN);
        // steaua trece la 17 s in aplicatie; in film o cerem la 3 s, altfel
        // un film scurt n-ar prinde-o si n-am sti daca se deseneaza
        m.set_stea_la(3000);
        for i in 0..sec * 2 {
            for _ in 0..10 {
                slint::platform::update_timers_and_animations();
                fereastra.request_redraw();
                fereastra.draw_if_needed(|r| {
                    r.render(&mut buf, w as usize);
                });
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            scrie(&buf, &format!("film-{i:02}.png"));
        }
    }
}
