//! Fotografiaza lista cu panoul de detalii, prin comenzile adevarate: intai
//! lista pe toata latimea, apoi clic pe un rand (panoul deschis, cu impact si
//! nota), apoi panoul tras mai lat.
//!
//!   cargo run --release -p gmotion-app --example captura_detalii -- \
//!       instantaneu.json SURSA BAZA inchis.png deschis.png lat.png \
//!       [schema.obiect] [--tema intunecat|luminos] [--limba ro|en]
use std::rc::Rc;

use gmotion_app::rutare::{Aplicatie, Comanda};
use gmotion_db::SursaObiecte;
use gmotion_fereastra::{
    aplica_tema, incarca_detalii, incarca_lista, incarca_previzualizare, AntetLista,
    FereastraLista, Mod,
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

fn scrie(fereastra: &MinimalSoftwareWindow, w: u32, h: u32, cale: &str) {
    fereastra.request_redraw();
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
    if a.len() < 7 {
        eprintln!(
            "folosire: captura_detalii instantaneu.json SURSA BAZA inchis.png deschis.png lat.png [schema.obiect] [--tema intunecat|luminos] [--limba ro|en]"
        );
        std::process::exit(2);
    }
    let tema = match a
        .iter()
        .position(|x| x == "--tema")
        .and_then(|i| a.get(i + 1))
    {
        Some(t) if t == "luminos" => Mod::Luminos,
        _ => Mod::Intunecat,
    };
    let mut fisier = gmotion_db::SursaFixture::din_fisier(&a[1]).expect("instantaneul se citeste");
    let server = fisier.descriere();
    let sursa = modul::pregateste(&fisier.obiecte(&a[2]).expect("baza sursa"));
    let tinta = modul::pregateste(&fisier.obiecte(&a[3]).expect("baza tinta"));
    let comparare = modul::compara(&a[2], &sursa, &[(a[3].clone(), tinta.clone())], |_| {});
    let mut app = Aplicatie::noua(
        comparare.randuri,
        sursa,
        vec![(a[3].clone(), tinta)],
        modul::Revizuire::noua(),
    );
    app.asigura_detalii(0, 40);

    // `--latime N` / `--inaltime N`: ecranul se fotografiaza si la rezolutii
    // mici (1366x768 e cel mai comun laptop), ca sa se vada ce iese din el
    let numar = |f: &str, implicit: u32| -> u32 {
        a.iter()
            .position(|x| x == f)
            .and_then(|i| a.get(i + 1))
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(implicit)
    };
    let (w, h) = (numar("--latime", 1440), numar("--inaltime", 900));
    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let ui = FereastraLista::new().expect("fereastra listei");
    aplica_tema(&ui, tema);
    // `--limba ro|en`: pana la auditul 2026-11-23 numai `captura_lista` o
    // accepta, deci interfata in engleza nu se putea vedea pe 3 din 4 ecrane
    // (C-S9). Butonul de limba are nevoie si de lista limbilor, altfel se
    // deseneaza gol.
    let limba = a
        .iter()
        .position(|x| x == "--limba")
        .and_then(|i| a.get(i + 1))
        .and_then(|n| gmotion_core::Limba::din_nume(n))
        .unwrap_or_default();
    gmotion_fereastra::aplica_limba(&ui, limba);
    {
        use gmotion_core::Limba;
        let etichete: Vec<slint::SharedString> = Limba::toate()
            .iter()
            .map(|x| slint::SharedString::from(x.nume().to_uppercase()))
            .collect();
        let ap = gmotion_fereastra::AreAplicatie::aplicatie(&ui);
        ap.set_limbi(slint::ModelRc::new(slint::VecModel::from(etichete)));
        ap.set_limba_aleasa(Limba::toate().iter().position(|x| *x == limba).unwrap_or(0) as i32);
        // bara laterala, ca in aplicatie: ecranul e unul de lucru
        let m = gmotion_app::meniu::Meniu::direct_in_conectare(&[gmotion_modul_diff_obiecte::NUME]);
        let (lucru, jos) = gmotion_app::meniu::zone_ui(&m, limba, &[]);
        ap.set_zone_bara(lucru);
        ap.set_zone_bara_jos(jos);
        ap.set_zona_activa(gmotion_modul_diff_obiecte::NUME.into());
        {
            use gmotion_app::stare::EcranAplicatie::Lista;
            ap.set_bara_lata(!Lista.bara_stransa((w as f32) < Lista.prag_bara_lata()));
        }
        ap.set_nucleu_bara(gmotion_fereastra::marca::nucleu(
            38,
            gmotion_fereastra::marca::Poza::la(gmotion_fereastra::marca::T_REPAUS),
            true,
            true,
        ));
        ap.set_sfera_noua_bara(gmotion_fereastra::marca::sfera_noua(26, 0.0));
        ap.set_before_nume(a[2].clone().into());
        ap.set_after_nume(a[3].clone().into());
        ap.set_before_ok(true);
        ap.set_after_ok(true);
    }
    let incarca = |ui: &FereastraLista, app: &Aplicatie| {
        incarca_lista(
            ui,
            &AntetLista {
                servere: &server,
                in_plan: app.lista().in_plan().len(),
            },
            app.lista(),
        );
        if let Some((s, t, setari)) = app.texte_obiect() {
            incarca_previzualizare(ui, s, t, &setari);
        }
        incarca_detalii(
            ui,
            &app.panou_detalii()
                .pentru_fereastra(gmotion_fereastra::limba_curenta(ui)),
        );
    };

    incarca(&ui, &app);
    ui.show().expect("se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));
    scrie(&fereastra, w, h, &a[4]);

    let p = a
        .get(7)
        .filter(|x| !x.starts_with("--"))
        .and_then(|cerut| {
            (0..app.lista().vizibile().len())
                .find(|&p| app.lista().obiect(p).is_some_and(|o| o.id() == *cerut))
        })
        .unwrap_or(2);
    app.comanda(Comanda::ClicPeRand(p));
    let (baza, id) = app.obiect().map(|o| o.cheie()).unwrap_or_default();
    app.comanda(Comanda::PuneNota(
        baza,
        id,
        "Am ramas aici: de verificat cu echipa de facturare.".into(),
    ));
    app.comanda(Comanda::ComutaRevizuit);
    incarca(&ui, &app);
    assert!(ui.get_detalii_deschise(), "clicul pe rand deschide panoul");
    scrie(&fereastra, w, h, &a[5]);

    ui.set_latime_detalii(640.0);
    scrie(&fereastra, w, h, &a[6]);
    println!(
        "{} ({}, {}, {})",
        app.obiect().map(|o| o.id()).unwrap_or_default(),
        a[4],
        a[5],
        a[6]
    );
}
