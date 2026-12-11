//! Randeaza ecranul de conectare fara ecran, intr-un PNG, cu datele din
//! macheta (`cercetare/machete/conectare-noua/`), ca sa se poata compara.
//!
//!   cargo run --release -p gmotion-fereastra --example captura_conectare -- iesire.png \
//!       [--tema intunecat|luminos] [--limba ro|en] [--alta] [--latime N --inaltime N] [--sistem 1.5]
//!       [--servere N [--filtru TEXT]] [--scara K] [--situatie gol|eroare]
//!
//! `--servere N`: N servere gasite in retea sub campul martorului (etapa 33:
//! 15 la Mihai); `--filtru` e textul din campul de server.
//!
//! `--latime` / `--inaltime` sunt pixeli de ecran; `--sistem` e marirea din
//! Windows. Scara se pune ca in aplicatie (`scara.rs`).
use std::rc::Rc;

use gmotion_fereastra::model_conectare::{
    Acreditari, Conectare, Parte, Recenta, ServerGasit, StareConexiune,
};
use gmotion_fereastra::{aplica_tema, incarca_conectare, incarca_jurnal, FereastraConectare, Mod};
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
    let cale = a.get(1).cloned().unwrap_or_else(|| "conectare.png".into());

    // datele din macheta `cercetare/machete/conectare-noua/`; `--alta`
    // fotografiaza varianta cu modificata pe alt server
    let alta = a.iter().any(|x| x == "--alta");
    let baze: Vec<String> = [
        "CharismaDev",
        "CharismaProd",
        "CharismaTest",
        "Charisma_Copy",
        "CharismaWMS",
        "CharismaHR",
        "CharismaHR_Test",
        "CharismaFin",
        "CharismaFin_2024",
        "CharismaB2B",
        "CharismaB2B_Dev",
        "Charisma_Raportare",
        "master_copie",
        "Arhiva_2023",
    ]
    .iter()
    .map(|b| b.to_string())
    .collect();
    let mut c = Conectare::noua();
    c.sursa = Parte {
        server: "SRV-DEV\\SQL2019".into(),
        acreditari: Acreditari::noi("deploy_ro", "nu se vede"),
        baza: "CharismaDev".into(),
        baze: baze.clone(),
        stare: StareConexiune::Conectat("conectat · SQL Server 2019 · 14 baze".into()),
        auth_windows: false,
        ..Parte::default()
    };
    if alta {
        c.pune_aceeasi_conexiune(false);
        c.baza = Parte {
            server: "srv-prod.firma.local,1433".into(),
            acreditari: Acreditari::noi("deploy_ro", "nu se vede"),
            baza: "CharismaProd".into(),
            baze: vec![
                "CharismaProd".into(),
                "CharismaProd_Arhiva".into(),
                "CharismaProd_Test".into(),
            ],
            stare: StareConexiune::Conectat("conectat · SQL Server 2016 SP2 · 3 baze".into()),
            auth_windows: false,
            ..Parte::default()
        };
    } else {
        c.pune_aceeasi_conexiune(true);
        c.alege_baza_modificata("CharismaProd");
    }
    // in macheta lista e inchisa; `--servere N` o deschide cu N servere
    let servere = a
        .iter()
        .position(|x| x == "--servere")
        .and_then(|i| a.get(i + 1))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    if servere > 0 {
        c.sursa.servere_gasite = (0..servere)
            .map(|i| match i % 3 {
                0 => ServerGasit::nou(format!("TS24{:02}\\MIHAIG", i)),
                1 => ServerGasit::nou(format!("TS24{:02}\\SQL2019", i)),
                _ => ServerGasit {
                    nume: format!("SRV-{:02}", i),
                    implicita: true,
                    cluster: i % 2 == 0,
                },
            })
            .collect();
        c.sursa.server = a
            .iter()
            .position(|x| x == "--filtru")
            .and_then(|i| a.get(i + 1))
            .cloned()
            .unwrap_or_else(|| c.sursa.servere_gasite[0].nume.clone());
    }
    c.recente = vec![
        Recenta {
            sursa: "CharismaDev".into(),
            server: "SRV01".into(),
            baza: "CharismaProd".into(),
            cand: "ieri, 17:40".into(),
            progres: "124 din 336 revizuite".into(),
            baze: vec!["CharismaProd".into(), "Charisma_Copy".into()],
            ..Default::default()
        },
        Recenta {
            sursa: "CharismaTest".into(),
            server: "SRV01".into(),
            baza: "CharismaProd".into(),
            cand: "luni, 10:12".into(),
            progres: "deploy facut".into(),
            ..Default::default()
        },
    ];

    // `--situatie gol|eroare`: starile din macheta A (2026-12-09) — nimic
    // completat, sau parola gresita la Before
    match a
        .iter()
        .position(|x| x == "--situatie")
        .and_then(|i| a.get(i + 1))
        .map(String::as_str)
    {
        Some("gol") => {
            c = Conectare::noua();
            c.sursa.auth_windows = false;
            c.pune_aceeasi_conexiune(true);
        }
        Some("eroare") => {
            let recente = std::mem::take(&mut c.recente);
            c = Conectare::noua();
            c.recente = recente;
            c.sursa.server = "SRV-DEV\\SQL2019".into();
            c.sursa.auth_windows = false;
            c.sursa.acreditari = Acreditari::noi("deploy_ro", "gresita");
            c.sursa.stare = StareConexiune::Eroare(
                "GM-DB-002 · Login esuat pentru \"deploy_ro\". Verifica parola.".into(),
            );
            c.pune_aceeasi_conexiune(true);
        }
        _ => {}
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
    let ui = FereastraConectare::new().expect("fereastra nu se creeaza");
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
    }
    incarca_conectare(&ui, &c);
    incarca_jurnal(
        &slint::ComponentHandle::global::<gmotion_fereastra::Jurnal>(
            gmotion_fereastra::AreAplicatie::aplicatie(&ui),
        ),
        &[
            "[INFO] 10:30:45 gmotion::db deschid conexiunea server=SRV-DEV\\SQL2019 baza=master"
                .into(),
            "[WARN] 10:30:45 gmotion::db certificatul serverului nu se verifica".into(),
            "[INFO] 10:30:46 gmotion::db baze citite sursa=true baze=14".into(),
            "[INFO] 10:30:47 gmotion::app actiune ecran=conectare nume=baza_schimbata".into(),
        ],
    );
    ui.show().expect("fereastra nu se arata");
    let sistem: f32 = a
        .iter()
        .position(|x| x == "--sistem")
        .and_then(|i| a.get(i + 1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    // `--scara K`: scara impusa. Cu `--latime` = latimea ferestrei minus
    // bara laterala, ecranul iese exact ca zona lui din aplicatie (scara se
    // calculeaza acolo pe toata fereastra), de pus langa macheta decupata.
    let k = a
        .iter()
        .position(|x| x == "--scara")
        .and_then(|i| a.get(i + 1))
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or_else(|| {
            gmotion_fereastra::scara::scara(w as f32 / sistem, h as f32 / sistem, sistem)
        });
    let factor = sistem * k;
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged {
            scale_factor: factor,
        });
    fereastra.set_size(slint::PhysicalSize::new(w, h));
    ui.set_scund((h as f32 / factor) < 820.0);
    // `--offline`: ecranul de comparare offline (doua texte lipite), ca in
    // macheta `cercetare/machete/zone/` — se alege din bara laterala
    if a.iter().any(|x| x == "--offline") {
        let off = gmotion_fereastra::FereastraOffline::din(
            gmotion_fereastra::AreAplicatie::aplicatie(&ui),
        );
        off.show().expect("ecranul offline se arata");
        // `--obiecte`: lista de obiecte a unui instantaneu, peste panou
        if a.iter().any(|x| x == "--obiecte") {
            let obiecte: Vec<slint::SharedString> = [
                "CharismaERP_Referinta · dbo.uspFactura",
                "CharismaERP_Referinta · dbo.uspSoldClient",
                "CharismaERP_Referinta · dbo.vwClientiActivi",
                "CharismaERP_Client2_Prod · dbo.uspFactura",
                "CharismaERP_Client2_Prod · dbo.uspPatchUrgent",
                "CharismaERP_Client3_Test · vanzari.uspVanzari",
            ]
            .iter()
            .map(|x| slint::SharedString::from(*x))
            .collect();
            off.set_obiecte(slint::ModelRc::new(slint::VecModel::from(obiecte)));
            off.set_alege_obiect(true);
        }
        off.set_sursa(
            "CREATE PROCEDURE dbo.Factura_Validare\n    @IdFactura INT,\n    @Plafon MONEY = 5000\nAS\nBEGIN\n    SET NOCOUNT ON;\n\n    -- plafonul vine din parametrul procedurii\n    DECLARE @Limita MONEY = @Plafon;\n\n    SELECT f.Id, f.Total, f.DataEmitere\n    FROM dbo.Factura f\n    WHERE f.Total <= @Limita\n      AND f.Id = @IdFactura;\nEND".into(),
        );
    }
    println!("scara {k:.2}, factor {factor:.2}");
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
    img.save(&cale).expect("PNG-ul nu se scrie");
    println!(
        "{} -> {cale}",
        if c.poate_compara() {
            "se poate compara"
        } else {
            "lipseste ceva"
        }
    );
}
