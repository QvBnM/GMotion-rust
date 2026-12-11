//! Fotografiaza zona Kit SQL (etapa 36), cu bara laterala, ca in aplicatie:
//! Before = o baza pe conexiunea de la Conexiuni, After = scriptul ales.
//! Amprenta vine din `Stare::alege_script`, adica exact drumul din fereastra.
//!
//!   cargo run --release -p gmotion-app --example captura_kit -- \
//!       deploy.sql iesire.png [--gol] [--limba en] [--tema luminos]
//!       [--latime W] [--inaltime H]
//!
//! `--gol`: inainte de alegerea scriptului (macheta pas2).
//! `--instantaneu inst.json --baza B --lista lista.png`: si lista de dupa
//! Compara, cu banda scriptului, pe baza B din instantaneu.
use std::rc::Rc;

use gmotion_fereastra::model_conectare::{Conectare, StareConexiune};
use gmotion_fereastra::{aplica_tema, FereastraConectare};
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

/// Bara laterala, ca in aplicatie, cu zona Kit aprinsa.
fn bara<T: gmotion_fereastra::AreAplicatie>(
    ui: &T,
    limba: gmotion_core::Limba,
    before: &str,
    script: Option<String>,
    ecran: gmotion_app::stare::EcranAplicatie,
    latime: f32,
) {
    let mut m = gmotion_app::meniu::Meniu::direct_in_conectare(&[gmotion_modul_diff_obiecte::NUME]);
    m.deschide_id(gmotion_app::meniu::ID_KIT);
    let (lucru, jos) = gmotion_app::meniu::zone_ui(&m, limba, &[]);
    let ap = ui.aplicatie();
    ap.set_zone_bara(lucru);
    ap.set_zone_bara_jos(jos);
    ap.set_zona_activa(gmotion_app::meniu::ID_KIT.into());
    // aceeasi regula ca aplicatia (etapa 44)
    ap.set_bara_lata(!ecran.bara_stransa(latime < ecran.prag_bara_lata()));
    ap.set_nucleu_bara(gmotion_fereastra::marca::nucleu(
        38,
        gmotion_fereastra::marca::Poza::la(gmotion_fereastra::marca::T_REPAUS),
        true,
        script.is_some(),
    ));
    ap.set_sfera_noua_bara(gmotion_fereastra::marca::sfera_noua(26, 0.0));
    ap.set_before_nume(before.into());
    ap.set_before_ok(true);
    ap.set_after_ok(script.is_some());
    ap.set_after_nume(
        script
            .unwrap_or_else(|| gmotion_fereastra::texte::texte(limba).neconectat.into())
            .into(),
    );
    let etichete: Vec<slint::SharedString> = gmotion_core::Limba::toate()
        .iter()
        .map(|x| slint::SharedString::from(x.nume().to_uppercase()))
        .collect();
    ap.set_limbi(slint::ModelRc::new(slint::VecModel::from(etichete)));
    ap.set_limba_aleasa(
        gmotion_core::Limba::toate()
            .iter()
            .position(|x| *x == limba)
            .unwrap_or(0) as i32,
    );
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
    if a.len() < 3 {
        eprintln!("folosire: captura_kit deploy.sql iesire.png [--gol] [--limba en] [--tema T]");
        std::process::exit(2);
    }
    let are = |f: &str| a.iter().any(|x| x == f);
    let dupa = |f: &str| a.iter().position(|x| x == f).and_then(|i| a.get(i + 1));
    let limba = dupa("--limba")
        .and_then(|n| gmotion_fereastra::texte::Limba::din_nume(n))
        .unwrap_or_default();
    let tema = dupa("--tema")
        .and_then(|n| gmotion_fereastra::Mod::din_nume(n))
        .unwrap_or_default();

    let mut c = Conectare::noua();
    c.limba = limba;
    c.kit = true;
    c.sursa.server = "srv-prod".into();
    c.sursa.stare = StareConexiune::Conectat("conectat, SQL Server 2019".into());
    c.sursa.baze = [
        "CharismaDev",
        "CharismaProd",
        "CharismaTest",
        "Charisma_Copy",
        "CharismaWMS",
        "CharismaHR",
        "CharismaHR_Test",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    c.sursa.baza = "CharismaProd".into();
    let d = std::env::temp_dir().join(format!("gmotion-captura-kit-{}", std::process::id()));
    let sesiuni = gmotion_platforma::Sesiuni::in_director(
        gmotion_modul_diff_obiecte::NUME,
        d.join("sesiuni"),
    )
    .expect("sesiunile");
    let mut s = gmotion_app::stare::Stare::noua(c, sesiuni);
    if !are("--gol") {
        s.alege_script(std::path::Path::new(&a[1]));
    }
    let script = match &s.kit_amprenta {
        Some(Ok(k)) => Some(k.nume.clone()),
        _ => None,
    };

    let numar = |f: &str, implicit: u32| dupa(f).and_then(|x| x.parse().ok()).unwrap_or(implicit);
    let (w, h) = (numar("--latime", 1440), numar("--inaltime", 900));
    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let ui = FereastraConectare::new().expect("fereastra");
    aplica_tema(&ui, tema);
    gmotion_fereastra::aplica_limba(&ui, limba);
    bara(
        &ui,
        limba,
        "CharismaProd",
        script.clone(),
        gmotion_app::stare::EcranAplicatie::Conectare,
        w as f32,
    );
    ui.show().expect("se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));
    gmotion_fereastra::incarca_conectare(&ui, &s.conectare);
    gmotion_fereastra::incarca_kit(&ui, &s.kit_afisat(limba));
    scrie(&fereastra, w, h, &a[2]);
    ui.hide().expect("se ascunde");

    if let (Some(inst), Some(baza), Some(iesire)) =
        (dupa("--instantaneu"), dupa("--baza"), dupa("--lista"))
    {
        s.conectare.instantaneu = Some(inst.clone());
        s.conectare.sursa.baza = baza.clone();
        let r = gmotion_app::pornire::compara(&s.conectare).expect("compararea Kit");
        s.primeste_compararea(r);
        let banda = s.banda_script(limba);
        let server = s.server.clone();
        let app = s.app.as_mut().expect("compararea a dat lista");
        let lista_ui = gmotion_fereastra::FereastraLista::new().expect("lista");
        aplica_tema(&lista_ui, tema);
        gmotion_fereastra::aplica_limba(&lista_ui, limba);
        bara(
            &lista_ui,
            limba,
            baza,
            script,
            gmotion_app::stare::EcranAplicatie::Lista,
            w as f32,
        );
        lista_ui.show().expect("se arata");
        fereastra.set_size(slint::PhysicalSize::new(w, h));
        app.asigura_detalii(0, 40);
        gmotion_fereastra::incarca_lista(
            &lista_ui,
            &gmotion_fereastra::AntetLista {
                servere: &server,
                in_plan: app.lista().in_plan().len(),
            },
            app.lista(),
        );
        gmotion_fereastra::incarca_banda_script(&lista_ui, &banda);
        gmotion_fereastra::incarca_detalii(&lista_ui, &app.panou_detalii().pentru_fereastra(limba));
        if let Some((x, y, setari)) = app.texte_obiect() {
            gmotion_fereastra::incarca_previzualizare(&lista_ui, x, y, &setari);
        }
        scrie(&fereastra, w, h, iesire);
    }
    std::fs::remove_dir_all(&d).ok();
}
