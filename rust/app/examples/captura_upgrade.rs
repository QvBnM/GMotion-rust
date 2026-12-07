//! Fotografiaza zona Upgrade CORE (etapa 40), cu bara laterala, ca in
//! aplicatie: formularul (Before = MARTOR, After = UPGRADE) si lista de dupa
//! Compara, restransa, cu banda. Compararea e `pornire::compara` pe
//! instantaneu, adica exact drumul din fereastra.
//!
//!   cargo run --release -p gmotion-app --example captura_upgrade -- \
//!       upgrade.json MARTOR UPGRADE conectare.png lista.png [--limba en] [--tema luminos]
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

/// Bara laterala, ca in aplicatie, cu zona Upgrade aprinsa.
fn bara<T: gmotion_fereastra::AreAplicatie>(
    ui: &T,
    limba: gmotion_core::Limba,
    before: &str,
    after: Option<String>,
) {
    let script = after;
    let mut m = gmotion_app::meniu::Meniu::direct_in_conectare(&[
        gmotion_modul_diff_obiecte::NUME,
        gmotion_modul_upgrade::NUME,
    ]);
    m.deschide_id(gmotion_modul_upgrade::NUME);
    let (lucru, jos) = gmotion_app::meniu::zone_ui(&m, limba, &[]);
    let ap = ui.aplicatie();
    ap.set_zone_bara(lucru);
    ap.set_zone_bara_jos(jos);
    ap.set_zona_activa(gmotion_modul_upgrade::NUME.into());
    ap.set_bara_lata(true);
    ap.set_sfera_bara(gmotion_fereastra::cer::sfera_stare(
        160,
        0.09,
        true,
        script.is_some(),
    ));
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
        .map(|x| slint::SharedString::from(x.eticheta()))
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
    if a.len() < 6 {
        eprintln!(
            "folosire: captura_upgrade upgrade.json MARTOR UPGRADE conectare.png lista.png [--limba en] [--tema T]"
        );
        std::process::exit(2);
    }
    let dupa = |f: &str| a.iter().position(|x| x == f).and_then(|i| a.get(i + 1));
    let limba = dupa("--limba")
        .and_then(|n| gmotion_fereastra::texte::Limba::din_nume(n))
        .unwrap_or_default();
    let tema = dupa("--tema")
        .and_then(|n| gmotion_fereastra::Mod::din_nume(n))
        .unwrap_or_default();
    let (inst, martor, upgrade) = (&a[1], &a[2], &a[3]);

    // formularul, ca dupa conectarea la server (bazele din instantaneu)
    let baze: Vec<String> = gmotion_db::SursaFixture::din_fisier(inst)
        .and_then(|mut f| gmotion_db::SursaObiecte::baze(&mut f))
        .expect("instantaneul se citeste");
    let mut c = Conectare::noua();
    c.limba = limba;
    c.upgrade = true;
    for p in [&mut c.sursa, &mut c.baza] {
        p.server = "srv-erp".into();
        p.stare = StareConexiune::Conectat("conectat, SQL Server 2019".into());
        p.baze = baze.clone();
    }
    c.sursa.baza = martor.clone();
    c.baza.baza = upgrade.clone();
    let d = std::env::temp_dir().join(format!("gmotion-captura-upgrade-{}", std::process::id()));
    let sesiuni = gmotion_platforma::Sesiuni::in_director(
        gmotion_modul_diff_obiecte::NUME,
        d.join("sesiuni"),
    )
    .expect("sesiunile");
    let mut s = gmotion_app::stare::Stare::noua(c, sesiuni);

    let (w, h) = (1440, 900);
    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let ui = FereastraConectare::new().expect("fereastra");
    aplica_tema(&ui, tema);
    gmotion_fereastra::aplica_limba(&ui, limba);
    bara(&ui, limba, martor, Some(upgrade.clone()));
    ui.show().expect("se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));
    s.conectare.sincronizeaza();
    gmotion_fereastra::incarca_conectare(&ui, &s.conectare);
    scrie(&fereastra, w, h, &a[4]);
    ui.hide().expect("se ascunde");

    // compararea, pe instantaneu
    s.conectare.instantaneu = Some(inst.clone());
    let r = gmotion_app::pornire::compara(&s.conectare).expect("compararea Upgrade");
    s.primeste_compararea(r);
    let banda = s.banda_upgrade(limba);
    let server = s.server.clone();
    let app = s.app.as_mut().expect("compararea a dat lista");
    let lista_ui = gmotion_fereastra::FereastraLista::new().expect("lista");
    aplica_tema(&lista_ui, tema);
    gmotion_fereastra::aplica_limba(&lista_ui, limba);
    bara(&lista_ui, limba, martor, Some(upgrade.clone()));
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
    gmotion_fereastra::incarca_banda_upgrade(&lista_ui, &banda);
    gmotion_fereastra::incarca_detalii(&lista_ui, &app.panou_detalii().pentru_fereastra(limba));
    if let Some((x, y, setari)) = app.texte_obiect() {
        gmotion_fereastra::incarca_previzualizare(&lista_ui, x, y, &setari);
    }
    scrie(&fereastra, w, h, &a[5]);
    std::fs::remove_dir_all(&d).ok();
}
