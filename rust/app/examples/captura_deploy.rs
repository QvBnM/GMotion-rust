//! Fotografiaza ecranul de deploy pe drumul adevarat: compararea dintr-un
//! instantaneu, obiecte puse „in plan" prin comenzi, garda pe ce se
//! reciteste, iar optional scrierea intr-un director temporar.
//!
//!   cargo run --release -p gmotion-app --example captura_deploy -- \
//!       instantaneu.json SURSA BAZA[,BAZA2] iesire.png [--tema intunecat|luminos] [--limba ro|en] [--scris] [--atinsa]
//!       [--cate N] [--ales K] [--filtru F] [--deschis] [--latime W] [--inaltime H]
//!
//! `--cate N`: cate obiecte intra in plan (implicit 6); `--ales K`: pasul ales
//! (de la 1; implicit prima problema, altfel 4); `--filtru F`: cipul planului
//! lung (0..3); `--deschis`: scriptul planului lung deschis.
use std::rc::Rc;

use gmotion_app::deploy::{ecran, StareDeploy};
use gmotion_app::pornire;
use gmotion_app::rutare::{Aplicatie, Comanda};
use gmotion_fereastra::model_conectare::Conectare;
use gmotion_fereastra::{aplica_tema, incarca_deploy, FereastraDeploy, Mod};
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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 {
        eprintln!("folosire: captura_deploy instantaneu.json SURSA BAZA iesire.png [--tema T] [--scris] [--atinsa]");
        std::process::exit(2);
    }
    let are = |f: &str| a.iter().any(|x| x == f);
    let mut c = Conectare::noua();
    c.instantaneu = Some(a[1].clone());
    c.sursa.baza = a[2].clone();
    // mai multe baze tinta, cu virgula: planul pe grupuri
    let baze: Vec<String> = a[3].split(',').map(str::to_string).collect();
    c.baza.baza = baze[0].clone();
    if baze.len() > 1 {
        c.baza.alese = baze.clone();
    }
    let r = pornire::compara(&c).expect("compararea");
    let mut app = Aplicatie::noua(r.randuri, r.sursa, r.tinte, modul::Revizuire::noua());
    let numar_arg = |f: &str| -> Option<usize> {
        a.iter()
            .position(|x| x == f)
            .and_then(|i| a.get(i + 1))
            .and_then(|v| v.parse::<usize>().ok())
    };
    let cate = numar_arg("--cate").unwrap_or(6);
    // Primele sase obiecte **care se pot deploia**, in plan, prin aceleasi
    // comenzi ca fereastra. Nu „primele sase randuri": de la etapa 28 primele
    // sunt tabele, care se refuza din plan, iar captura iesea cu planul gol si
    // cu propozitia rupta (C-D6 din auditul 2026-11-23).
    for p in 0..app.lista().vizibile().len() {
        if app.lista().in_plan().len() >= cate {
            break;
        }
        app.comanda(Comanda::Selecteaza(p));
        app.comanda(Comanda::ComutaInPlan);
    }
    let puse = app.lista().in_plan().len();
    assert!(
        puse > 0,
        "instantaneul n-are niciun obiect deployabil: captura n-ar arata nimic"
    );
    app.comanda(Comanda::DeschideDeploy);
    let mut st = StareDeploy::nou(app.plan(&a[2], "2026-11-18 14:41"));
    let recitit = pornire::compara(&c).expect("recitirea");
    if are("--atinsa") {
        // cineva a schimbat in baza primul obiect din plan intre timp
        let mut tinte = recitit.tinte.clone();
        if let (Some(p), Some((_, t))) = (st.plan.pasi.first(), tinte.first_mut()) {
            if let Some(o) = t.get_mut(&p.obiect) {
                o.definitie.push_str("\n-- schimbat de altcineva");
            }
        }
        st.aplica_verificarea(recitit.sursa, tinte, "14:52");
    } else {
        st.aplica_verificarea(recitit.sursa, recitit.tinte, "14:52");
    }
    let director = std::env::temp_dir().join("gmotion-captura-deploy");
    if are("--scris") {
        std::fs::remove_dir_all(&director).ok();
        st.scrie(&director, "2026-11-18 14:53", &Default::default());
    }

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
    let ui = FereastraDeploy::new().expect("fereastra");
    let tema = a
        .iter()
        .position(|x| x == "--tema")
        .and_then(|i| a.get(i + 1))
        .and_then(|n| Mod::din_nume(n))
        .unwrap_or_default();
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
        ap.set_bara_lata(false);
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
    let e = ecran(
        &st,
        app.sursa(),
        app.tinte(),
        &app.texte_finale(),
        &director.display().to_string(),
        10,
        gmotion_core::Limba::Romana,
    );
    // pasul ales: cel dat, altfel prima problema, altfel al patrulea (machetele)
    let ales = numar_arg("--ales")
        .map(|k| k.saturating_sub(1))
        .or_else(|| gmotion_fereastra::model_deploy::prima_problema(&e.pasi))
        .unwrap_or(3.min(e.pasi.len().saturating_sub(1)));
    ui.set_ales(ales as i32);
    ui.set_filtru(numar_arg("--filtru").unwrap_or(0) as i32);
    ui.set_script_deschis(are("--deschis"));
    incarca_deploy(&ui, &e);
    ui.show().expect("fereastra nu se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));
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
    img.save(&a[4]).expect("PNG-ul nu se scrie");
    println!("{} pasi, garda {:?} -> {}", e.pasi.len(), e.garda, a[4]);
    std::fs::remove_dir_all(&director).ok();
}
