//! Randeaza intrarea, cele trei stari ale barii laterale si un ecran
//! „in curand" in PNG, fara ecran fizic, ca sa se poata pune langa macheta
//! din `cercetare/machete/zone/`.
//!
//!   cargo run --release -p gmotion-app --example captura_intrare -- \
//!       /tmp [--latime 1440] [--inaltime 900] [--limba ro|en] [--tema intunecat|luminos]
//!       [--film <secunde>]
//!
//! `--film` scrie in plus `film-NN.png`, cate un cadru la 500 ms, atatea
//! secunde cate i se cer: asa se vede daca animatiile ambientale chiar se
//! misca. Ceasul animatiilor e cel adevarat, deci filmul tine exact atat.
//!
//! Zonele vin pe acelasi drum ca in aplicatie (`meniu::zone_ui`, pornit de la
//! numele modulelor inregistrate): o captura care si-ar construi singura
//! randurile ar putea arata altceva decat aplicatia.
use std::rc::Rc;

use gmotion_app::meniu::Meniu;
use gmotion_fereastra::{aplica_tema, AreAplicatie, FereastraCurand, FereastraIntrare};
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
    let m = FereastraIntrare::new().expect("intrarea nu se creeaza");
    let c = FereastraCurand::din(m.aplicatie());
    aplica_tema(&m, tema);
    gmotion_fereastra::aplica_limba(&m, limba);
    m.show().expect("intrarea nu se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));

    let cer = gmotion_fereastra::cer::cer(w, h);
    m.set_cer(cer.clone());
    c.set_cer(cer);
    m.set_sfera(gmotion_fereastra::cer::sfera(160, 0.09));
    m.set_panglici(gmotion_fereastra::cer::panglici(w, h));
    m.set_stea(gmotion_fereastra::cer::stea(210));
    // capturile arata intrarea asa cum o vede cineva care se uita la ea:
    // straturile care se misca exista doar cat ecranul e activ
    m.set_activ(true);

    let meniu = Meniu::nou(&[modul::NUME]);

    // ecranul „in curand" al primei zone care nu exista inca
    let viitoare = meniu
        .zone()
        .iter()
        .find(|z| !z.disponibila)
        .expect("exista o zona viitoare");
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
    // al treilea pas din cinci, ca bara de progres sa aiba ce arata
    m.set_progres(0.6);
    m.set_pas(
        format!(
            "{}  \u{00b7}  4 ms",
            gmotion_fereastra::texte::pas_pornire("sesiuni", limba)
        )
        .into(),
    );

    // zonele vin pe acelasi drum ca in aplicatie (`meniu::zone_ui`): o
    // captura care si-ar construi singura randurile ar putea arata altceva
    let (lucru, jos) = gmotion_app::meniu::zone_ui(&meniu, limba, &[]);
    let a = m.aplicatie();
    a.set_zone_bara(lucru);
    a.set_zone_bara_jos(jos);
    // sfera din bara e indicatorul de conexiune: Before conectat, After nu
    a.set_nucleu_bara(gmotion_fereastra::marca::nucleu(
        38,
        gmotion_fereastra::marca::Poza::la(gmotion_fereastra::marca::T_REPAUS),
        true,
        false,
    ));
    a.set_sfera_noua_bara(gmotion_fereastra::marca::sfera_noua(26, 0.0));
    a.set_zona_activa("conexiuni".into());
    a.set_before_nume("ERP_REF".into());
    a.set_after_nume(gmotion_fereastra::texte::texte(limba).neconectat.into());
    a.set_before_ok(true);
    a.set_after_ok(false);
    // butonul de limba se deseneaza gol fara lista limbilor (C-S9)
    {
        use gmotion_core::Limba;
        let etichete: Vec<slint::SharedString> = Limba::toate()
            .iter()
            .map(|x| slint::SharedString::from(x.eticheta()))
            .collect();
        a.set_limbi(slint::ModelRc::new(slint::VecModel::from(etichete)));
        a.set_limba_aleasa(Limba::toate().iter().position(|x| *x == limba).unwrap_or(0) as i32);
    }

    // cate cadre, pe ceasul adevarat al animatiilor
    let desen = |buf: &mut Vec<PremultipliedRgbaColor>, cadre: usize| {
        for _ in 0..cadre {
            // fara asta, animatiile nu avanseaza: bucla de evenimente a
            // Slint nu ruleaza, deci ceasul lor trebuie batut de mana
            slint::platform::update_timers_and_animations();
            fereastra.request_redraw();
            fereastra.draw_if_needed(|r| {
                r.render(buf, w as usize);
            });
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
    };

    // intrarea, in cei trei timpi ai machetei (`?faza=0,1,2`): nucleul
    // singur, celulele care vin, marca intreaga
    for (nume, asamblare, progres) in [
        ("intrare-faza0.png", 0.30f32, 0.0f32),
        ("intrare-faza1.png", 0.74, 0.6),
        ("intrare-faza2.png", 1.0, 1.0),
    ] {
        m.aplicatie().set_ecran(FereastraIntrare::ECRAN);
        m.set_aparitie(asamblare);
        m.set_progres(progres);
        m.set_sfera(gmotion_fereastra::cer::sfera_asamblare(
            160, 0.09, true, true, asamblare,
        ));
        desen(&mut buf, 6);
        scrie(&buf, nume);
    }
    m.set_aparitie(1.0);
    m.set_sfera(gmotion_fereastra::cer::sfera(160, 0.09));
    m.set_progres(0.6);

    // intrarea, apoi fiecare stare a barii pe un ecran de lucru
    for (nume, ecran, lata, deschisa) in [
        ("intrare.png", FereastraIntrare::ECRAN, true, false),
        ("bara-lata.png", 0, true, false),
        ("bara-stransa.png", 0, false, false),
        ("bara-deschisa.png", 0, false, true),
        ("curand.png", FereastraCurand::ECRAN, true, false),
    ] {
        let a = m.aplicatie();
        a.set_bara_lata(lata);
        a.set_bara_deschisa(deschisa);
        a.set_zona_activa(
            if ecran == FereastraCurand::ECRAN {
                viitoare.id.as_str()
            } else {
                "conexiuni"
            }
            .into(),
        );
        a.set_ecran(ecran);
        desen(&mut buf, 16);
        scrie(&buf, nume);
    }

    // etapa 35: butonul de versiune noua din josul barii, lata si stransa
    {
        let a = m.aplicatie();
        let g = slint::ComponentHandle::global::<gmotion_fereastra::Actualizare>(a);
        g.set_disponibila(true);
        g.set_versiune_noua("1d4ce75".into());
        a.set_zona_activa("conexiuni".into());
        a.set_ecran(0);
        for (nume, lata) in [
            ("bara-lata-actualizare.png", true),
            ("bara-stransa-actualizare.png", false),
        ] {
            a.set_bara_lata(lata);
            a.set_bara_deschisa(false);
            desen(&mut buf, 16);
            scrie(&buf, nume);
        }
        g.set_disponibila(false);
        a.set_bara_lata(true);
    }

    // filmul: intrarea, cadru la fiecare 500 ms
    if let Some(sec) = argument("--film").and_then(|s| s.parse::<u32>().ok()) {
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
