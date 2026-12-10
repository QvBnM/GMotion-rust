//! Randeaza intrarea, cele trei stari ale barii laterale si un ecran
//! „in curand" in PNG, fara ecran fizic, ca sa se poata pune langa macheta
//! din `cercetare/machete/zone/`.
//!
//!   cargo run --release -p gmotion-app --example captura_intrare -- \
//!       /tmp [--latime 1440] [--inaltime 900] [--limba ro|en] [--tema intunecat|luminos]
//!       [--t 1.0,3.0,13.4]
//!
//! `--t` alege timpii (secunde de la pornire) la care se scrie intrarea.
//!
//! Zonele vin pe acelasi drum ca in aplicatie (`meniu::zone_ui`, pornit de la
//! numele modulelor inregistrate): o captura care si-ar construi singura
//! randurile ar putea arata altceva decat aplicatia.
use std::rc::Rc;

use gmotion_app::meniu::Meniu;
use gmotion_fereastra::{
    aplica_tema, AreAplicatie, FereastraCurand, FereastraIntrare, FereastraOffline,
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
    let m = FereastraIntrare::new().expect("intrarea nu se creeaza");
    let c = FereastraCurand::din(m.aplicatie());
    aplica_tema(&m, tema);
    gmotion_fereastra::aplica_limba(&m, limba);
    m.show().expect("intrarea nu se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));

    c.set_cer(gmotion_fereastra::cer::cer(w, h));
    m.set_activ(true);
    {
        use gmotion_fereastra::intro::CULORI;
        let cul = |i: usize| slint::Color::from_rgb_u8(CULORI[i][0], CULORI[i][1], CULORI[i][2]);
        m.set_c_before(cul(0));
        m.set_c_after(cul(1));
        m.set_c_tert(cul(2));
    }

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

    // intrarea D: cadrele Rust plus textele Slint, la timpii din foile de
    // comparatie cu macheta (`capturi/intro-cadre.png`)
    let pune_cadru = |t: f32| {
        let k = gmotion_fereastra::intro::cadru(t, w as f32, h as f32, 1.0);
        m.set_cadru(k.imagine);
        m.set_scara(k.texte.scara);
        m.set_x0(k.texte.x0);
        m.set_y0(k.texte.y0);
        m.set_alfa(k.texte.alfa);
        m.set_tagline(k.texte.tagline);
        m.set_stare(k.texte.stare);
    };
    let timpi: Vec<f32> = argument("--t")
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![1.0, 3.0, 5.6, 8.4, 10.0, 11.6, 12.4, 13.4, 14.0]);
    m.aplicatie().set_ecran(FereastraIntrare::ECRAN);
    for t in &timpi {
        pune_cadru(*t);
        desen(&mut buf, 1);
        scrie(&buf, &format!("intro-{:05.2}.png", t));
    }
    // iesirea in bara: aplicatia pe ecranul de lucru, logo-ul crescand din
    // dala, lata si stransa
    {
        use gmotion_fereastra::intro;
        let a = m.aplicatie();
        a.set_ecran(0);
        for lata in [true, false] {
            a.set_bara_lata(lata);
            for dt in [0.05f32, 0.2, 0.4, 0.7] {
                let t = intro::T_APLICATIE + dt;
                let (sc, lum) = intro::iesire_in_bara(t);
                a.set_iesire_marca(intro::logo_iesind(lata, 1.0, sc, lum, true, false));
                a.set_iesire_marca_activa(true);
                desen(&mut buf, 1);
                scrie(
                    &buf,
                    &format!(
                        "iesire-{}-{:.2}.png",
                        if lata { "lata" } else { "stransa" },
                        dt
                    ),
                );
            }
        }
        a.set_iesire_marca_activa(false);
        a.set_bara_lata(true);
    }

    // intrarea, apoi fiecare stare a barii pe un ecran de lucru
    let conectare_lata = {
        use gmotion_app::stare::EcranAplicatie::Conectare;
        !Conectare.bara_stransa((w as f32) < Conectare.prag_bara_lata())
    };
    for (nume, ecran, lata, deschisa) in [
        // asa cum o aseaza aplicatia la latimea asta
        ("conexiuni.png", 0, conectare_lata, false),
        ("bara-lata.png", 0, true, false),
        ("bara-stransa.png", 0, false, false),
        ("bara-deschisa.png", 0, false, true),
        ("curand.png", FereastraCurand::ECRAN, conectare_lata, false),
        ("offline.png", 5, conectare_lata, false),
        ("sesiuni.png", 6, conectare_lata, false),
    ] {
        let a = m.aplicatie();
        a.set_bara_lata(lata);
        a.set_bara_deschisa(deschisa);
        a.set_zona_activa(
            match ecran {
                FereastraCurand::ECRAN => viitoare.id.as_str(),
                5 => gmotion_app::meniu::ID_OFFLINE,
                6 => gmotion_app::meniu::ID_SESIUNI,
                _ => "conexiuni",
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

    // etapa 45: compararea offline pe cele doua panouri, cu textul si cu
    // diferentele; sesiunea ei apare sub zona, cu numele din cod
    {
        const BEFORE: &str = "CREATE PROCEDURE dbo.uspRaportLunar\n    @luna INT,\n    @an   INT\nAS\nBEGIN\n    SET NOCOUNT ON;\n    -- raportul lunar\n    SELECT l.id, l.valoare, l.data\n    FROM dbo.Linii AS l\n    WHERE l.luna = @luna AND l.an = @an\n    ORDER BY l.data;\nEND";
        const AFTER: &str = "CREATE OR ALTER PROCEDURE dbo.uspRaportLunar\n    @luna INT,\n    @an   INT,\n    @doar_vizibile BIT = 1\nAS\nBEGIN\n    SET NOCOUNT ON;\n    -- raportul lunar, fara liniile sterse\n    SELECT l.id, l.valoare, l.data\n    FROM dbo.Linii AS l\n    WHERE l.luna = @luna AND l.an = @an\n      AND l.sters = 0\n      AND (@doar_vizibile = 0 OR l.vizibil = 1)\n    ORDER BY l.data DESC;\nEND";
        let d =
            std::env::temp_dir().join(format!("gmotion-captura-offline-{}", std::process::id()));
        let sesiuni = gmotion_platforma::Sesiuni::in_director(modul::NUME, d.join("sesiuni"))
            .expect("sesiunile");
        let mut p = gmotion_app::offline::Offline::noua();
        p.compara(&sesiuni, &[], BEFORE, AFTER, limba)
            .expect("compararea offline");
        p.termina_scrierile();
        while p.diferente().is_none() {
            p.verifica_calculul();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let recente = gmotion_app::stare::recente(&sesiuni, limba);
        let mut meniu = Meniu::nou(&[modul::NUME]);
        meniu.deschide_id(gmotion_app::meniu::ID_OFFLINE);
        let (lucru, jos) = gmotion_app::meniu::zone_ui(&meniu, limba, &recente);
        let a = m.aplicatie();
        a.set_zone_bara(lucru);
        a.set_zone_bara_jos(jos);
        a.set_zona_activa(format!("{}0", gmotion_app::meniu::ID_SESIUNE).into());
        a.set_bara_lata(conectare_lata);
        a.set_bara_deschisa(false);
        a.set_ecran(FereastraOffline::ECRAN);
        let o = FereastraOffline::din(a);
        o.set_sursa(BEFORE.into());
        o.set_tinta(AFTER.into());
        o.set_nume(p.nume.clone().into());
        o.set_arata_diferente(false);
        desen(&mut buf, 2);
        scrie(&buf, "offline-text.png");
        o.set_arata_diferente(true);
        desen(&mut buf, 1);
        if let Some(x) = p.diferente() {
            gmotion_fereastra::incarca_offline(&o, x.generatie, &x.model, x.rezumat);
        }
        desen(&mut buf, 2);
        scrie(&buf, "offline-diferente.png");
        let _ = std::fs::remove_dir_all(d);
    }
}
