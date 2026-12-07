//! Actualizarea fara retea: un descarcator fals care serveste fisiere din
//! memorie. Bug-urile pe care le prinde: un exe trunchiat sau altul decat cel
//! publicat ajunge in locul celui bun; o versiune mai veche e luata drept
//! noua; un manifest cu `..` in nume scrie in afara directorului.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gmotion_platforma::actualizare::{
    aplica, aplica_cu_pasi, citeste_manifest, compara, curata, FisierPublicat, Manifest,
    PasActualizare, Verdict, Versiune,
};
use gmotion_platforma::{Eroare, Rezultat};

const BAZA: &str = "https://exemplu.invalid/ultima";
const COMMIT_NOU: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const COMMIT_VECHI: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// Serveste URL-uri din memorie si tine minte ce s-a cerut.
#[derive(Default)]
struct Fals {
    continut: BTreeMap<String, Vec<u8>>,
    cerute: RefCell<Vec<String>>,
}

impl Fals {
    fn cu(mut self, nume: &str, octeti: &[u8]) -> Self {
        self.continut
            .insert(format!("{BAZA}/{nume}"), octeti.to_vec());
        self
    }
    fn ia(&self, url: &str) -> Rezultat<Vec<u8>> {
        self.cerute.borrow_mut().push(url.to_string());
        self.continut
            .get(url)
            .cloned()
            .ok_or_else(|| Eroare::ActualizareDescarcare {
                url: url.into(),
                detaliu: "404".into(),
            })
    }
}

impl gmotion_platforma::actualizare::Descarcator for Fals {
    fn text(&self, url: &str) -> Rezultat<String> {
        Ok(String::from_utf8(self.ia(url)?).unwrap())
    }
    fn fisier(&self, url: &str, tinta: &Path) -> Rezultat<()> {
        std::fs::write(tinta, self.ia(url)?).unwrap();
        Ok(())
    }
}

// Numele fisierului are un contor, nu doar marimea octetilor: `cargo test`
// ruleaza testele in paralel in acelasi proces, iar `b"nou-cli"` si
// `b"NOU-CLI"` (acelasi numar de octeti, alt continut) se bateau pe acelasi
// fisier. Amprenta din manifest era a altui test, si `aplica` cadea
// aleator, o rulare din cateva zeci.
fn sha(octeti: &[u8]) -> String {
    static CONTOR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = CONTOR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("gm-act-sha-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join(format!("{}-{n}", octeti.len()));
    std::fs::write(&f, octeti).unwrap();
    gmotion_platforma::actualizare::amprenta(&f).unwrap()
}

fn manifest(fisiere: &[(&str, &[u8])]) -> Manifest {
    Manifest {
        format: 1,
        commit: COMMIT_NOU.into(),
        branch: "main".into(),
        data: "2026-12-04T10:00:00Z".into(),
        mesaj: "proba".into(),
        fisiere: fisiere
            .iter()
            .map(|(n, o)| {
                (
                    n.to_string(),
                    FisierPublicat {
                        marime: o.len() as u64,
                        sha256: sha(o),
                    },
                )
            })
            .collect(),
    }
}

fn director(eticheta: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("gmotion-act-{eticheta}-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn versiune(commit: Option<&'static str>, data: Option<&'static str>) -> Versiune {
    Versiune {
        pachet: "0.1.0",
        commit,
        data,
    }
}

#[test]
fn amprenta_e_sha256_cunoscut() {
    // SHA-256("abc"), din FIPS 180-2
    assert_eq!(
        sha(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn manifestul_se_citeste_si_se_valideaza() {
    let m = manifest(&[("gmotion-ui.exe", b"nou")]);
    let json = serde_json::to_string(&m).unwrap();
    let fals = Fals::default().cu("versiune.json", json.as_bytes());
    assert_eq!(citeste_manifest(&fals, BAZA).unwrap(), m);
    // BOM-ul de la inceput nu strica nimic
    assert_eq!(Manifest::din_json(&format!("\u{feff}{json}")).unwrap(), m);
    assert_eq!(m.commit_scurt(), "bbbbbbb");
}

#[test]
fn manifestul_stricat_e_refuzat_cu_cod() {
    let bun = manifest(&[("gmotion-ui.exe", b"nou")]);
    let mut cazuri: Vec<Manifest> = Vec::new();
    let mut m = bun.clone();
    m.format = 2;
    cazuri.push(m);
    let mut m = bun.clone();
    m.commit = "xyz".into();
    cazuri.push(m);
    let mut m = bun.clone();
    m.data = "4 dec 2026".into();
    cazuri.push(m);
    let mut m = bun.clone();
    m.fisiere.clear();
    cazuri.push(m);
    for nume in ["../gmotion-ui.exe", "a/b.exe", "a\\b.exe", ".ascuns", ""] {
        let mut m = bun.clone();
        let f = m.fisiere.remove("gmotion-ui.exe").unwrap();
        m.fisiere.insert(nume.into(), f);
        cazuri.push(m);
    }
    let mut m = bun.clone();
    m.fisiere.get_mut("gmotion-ui.exe").unwrap().sha256 = "AB".repeat(32);
    cazuri.push(m);
    for m in cazuri {
        let e = Manifest::din_json(&serde_json::to_string(&m).unwrap()).unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-013", "{m:?}");
    }
    assert_eq!(
        Manifest::din_json("<html>").unwrap_err().cod(),
        "GM-PLAT-013"
    );
}

#[test]
fn verdictul_compara_commit_si_data() {
    let m = manifest(&[("gmotion-ui.exe", b"nou")]);
    assert_eq!(
        compara(&versiune(Some(COMMIT_NOU), None), &m),
        Verdict::LaZi
    );
    assert_eq!(
        compara(
            &versiune(Some(COMMIT_VECHI), Some("2026-12-01T00:00:00Z")),
            &m
        ),
        Verdict::Noua(m.clone())
    );
    // fara data: alt commit = mai nou
    assert_eq!(
        compara(&versiune(Some(COMMIT_VECHI), None), &m),
        Verdict::Noua(m.clone())
    );
    // un binar mai nou decat ce e publicat nu se „actualizeaza" inapoi
    assert_eq!(
        compara(
            &versiune(Some(COMMIT_VECHI), Some("2026-12-05T00:00:00Z")),
            &m
        ),
        Verdict::MaiNouaDecatPublicata(m.clone())
    );
    assert_eq!(
        compara(&versiune(None, None), &m),
        Verdict::Local(m.clone())
    );
}

#[test]
fn textul_versiunii() {
    assert_eq!(versiune(None, None).text(), "0.1.0");
    assert!(!versiune(None, None).publicata());
    let v = versiune(Some(COMMIT_NOU), Some("2026-12-04T10:00:00Z"));
    assert_eq!(v.text(), "0.1.0 bbbbbbb (2026-12-04)");
    assert!(v.publicata());
    assert_eq!(versiune(Some(COMMIT_NOU), None).text(), "0.1.0 bbbbbbb");
    // binarul de test e compilat local
    assert_eq!(
        gmotion_platforma::actualizare::versiune_curenta().publicata(),
        option_env!("GMOTION_COMMIT").is_some_and(|c| !c.is_empty())
    );
}

#[test]
fn aplica_inlocuieste_exe_ul_si_ce_exista_langa_el() {
    let d = director("aplica");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui"), ("gmotion.exe", b"nou-cli")]);
    let fals = Fals::default()
        .cu("gmotion-ui.exe", b"nou-ui")
        .cu("gmotion.exe", b"nou-cli");
    let r = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap();
    assert_eq!(r.fisiere, vec![d.join("gmotion-ui.exe")]);
    assert_eq!(std::fs::read(d.join("gmotion-ui.exe")).unwrap(), b"nou-ui");
    // `gmotion.exe` nu era in director: nu se aduce ce n-a cerut nimeni
    assert!(!d.join("gmotion.exe").exists());
    assert_eq!(fals.cerute.borrow().len(), 1);
    // vechiul ramane langa, pana la `curata`
    assert_eq!(
        std::fs::read(d.join("gmotion-ui.exe.vechi")).unwrap(),
        b"vechi-ui"
    );
    assert_eq!(curata(&d, &["gmotion-ui.exe", "gmotion.exe"]), 1);
    assert!(!d.join("gmotion-ui.exe.vechi").exists());
    assert_eq!(curata(&d, &["gmotion-ui.exe"]), 0);

    // a doua oara, cu ambele in director: se inlocuiesc amandoua
    std::fs::write(d.join("gmotion.exe"), b"vechi-cli").unwrap();
    std::fs::write(d.join("gmotion-ui.exe.vechi"), b"ramas").unwrap();
    let r = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap();
    assert_eq!(r.fisiere.len(), 2);
    assert_eq!(std::fs::read(d.join("gmotion.exe")).unwrap(), b"nou-cli");
}

/// Fereastra arata progresul din pasii astia: fara ei sta cateva secunde
/// fara nicio urma ca face ceva (Mihai, 2026-12-07).
#[test]
fn pasii_spun_ce_se_descarca_si_ce_se_inlocuieste() {
    let d = director("pasi");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    std::fs::write(d.join("gmotion.exe"), b"vechi-cli").unwrap();
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui"), ("gmotion.exe", b"nou-cli")]);
    let fals = Fals::default()
        .cu("gmotion-ui.exe", b"nou-ui")
        .cu("gmotion.exe", b"nou-cli");
    let pasi = RefCell::new(Vec::new());
    aplica_cu_pasi(&fals, BAZA, &m, &d, "gmotion-ui.exe", &|p| {
        pasi.borrow_mut().push(match p {
            PasActualizare::Descarc { nume, facute, din } => {
                format!("descarc {nume} {facute}/{din}")
            }
            PasActualizare::Inlocuiesc { nume, facute, din } => {
                format!("inlocuiesc {nume} {facute}/{din}")
            }
            PasActualizare::Gata { din } => format!("gata {din}"),
        });
    })
    .unwrap();
    let pasi = pasi.into_inner();
    // doua fisiere: doua descarcari, doua inlocuiri, apoi gata
    assert_eq!(pasi.len(), 5, "{pasi:?}");
    assert!(pasi[0].starts_with("descarc gmotion"), "{pasi:?}");
    assert!(pasi[1].ends_with("1/2"), "{pasi:?}");
    assert!(pasi[2].starts_with("inlocuiesc"), "{pasi:?}");
    assert_eq!(pasi[4], "gata 2");
    // niciun pas de inlocuire daca descarcarea cade: nu s-a atins nimic
    let fals = Fals::default().cu("gmotion-ui.exe", b"altceva");
    let pasi = RefCell::new(Vec::new());
    assert!(aplica_cu_pasi(&fals, BAZA, &m, &d, "gmotion-ui.exe", &|p| {
        pasi.borrow_mut()
            .push(matches!(p, PasActualizare::Descarc { .. }));
    })
    .is_err());
    assert!(
        pasi.borrow().iter().all(|descarc| *descarc),
        "s-a inlocuit ceva desi descarcarea a cazut: {:?}",
        pasi.borrow()
    );
}

#[test]
fn un_exe_trunchiat_sau_altul_nu_inlocuieste_nimic() {
    let d = director("verifica");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    std::fs::write(d.join("gmotion.exe"), b"vechi-cli").unwrap();
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui"), ("gmotion.exe", b"nou-cli")]);
    for (ui, cli) in [
        (&b"nou-ui"[..], &b"nou-c"[..]),   // trunchiat: marime gresita
        (&b"nou-ui"[..], &b"NOU-CLI"[..]), // aceeasi marime, alt continut
    ] {
        let fals = Fals::default()
            .cu("gmotion-ui.exe", ui)
            .cu("gmotion.exe", cli);
        let e = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-014");
        assert_eq!(
            std::fs::read(d.join("gmotion-ui.exe")).unwrap(),
            b"vechi-ui"
        );
        assert_eq!(std::fs::read(d.join("gmotion.exe")).unwrap(), b"vechi-cli");
        let ramase: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(ramase.len(), 2, "fara .nou ramase: {ramase:?}");
    }
}

#[test]
fn descarcarea_cazuta_nu_atinge_nimic() {
    let d = director("descarcare");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui")]);
    let e = aplica(&Fals::default(), BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-012");
    assert_eq!(
        std::fs::read(d.join("gmotion-ui.exe")).unwrap(),
        b"vechi-ui"
    );
}

#[test]
fn exe_ul_care_ruleaza_trebuie_sa_fie_publicat() {
    let d = director("lipsa");
    let m = manifest(&[("gmotion.exe", b"nou-cli")]);
    let e = aplica(&Fals::default(), BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-013");
}

#[test]
fn vechiul_care_nu_se_poate_sterge_opreste_inlocuirea() {
    let d = director("inlocuire");
    // un `.vechi` care nu se poate sterge (pe Windows: exe-ul de data trecuta
    // inca ruleaza); aici, un director nevid
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui")]);
    let fals = Fals::default().cu("gmotion-ui.exe", b"nou-ui");
    std::fs::create_dir_all(d.join("gmotion-ui.exe.vechi").join("plin")).unwrap();
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    let e = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-015");
    assert_eq!(
        std::fs::read(d.join("gmotion-ui.exe")).unwrap(),
        b"vechi-ui"
    );
    assert!(!d.join("gmotion-ui.exe.nou").exists());
}

#[test]
fn url_ul_de_baza_vine_din_mediu() {
    // singurul test din fisier care umbla la mediu: nu are nevoie de lacat
    // fata de celelalte, dar il ia ca sa ramana corect daca apar altele
    static LACAT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _l = LACAT.lock().unwrap_or_else(|e| e.into_inner());
    use gmotion_platforma::actualizare::{url_baza, URL_IMPLICIT, VAR_URL};
    std::env::set_var(VAR_URL, "file:///tmp/rel/ ");
    assert_eq!(url_baza(), "file:///tmp/rel");
    std::env::set_var(VAR_URL, "");
    assert_eq!(url_baza(), URL_IMPLICIT);
    std::env::remove_var(VAR_URL);
    assert_eq!(url_baza(), URL_IMPLICIT);
}

#[test]
fn curl_aduce_text_si_fisier_si_spune_cand_nu_poate() {
    use gmotion_platforma::actualizare::{Curl, Descarcator};
    if std::process::Command::new("curl")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("SARIT: curl lipseste");
        return;
    }
    let d = director("curl");
    std::fs::write(d.join("versiune.json"), b"{\"a\":1}").unwrap();
    let url = format!("file://{}", d.join("versiune.json").display());
    assert_eq!(Curl.text(&url).unwrap(), "{\"a\":1}");
    Curl.fisier(&url, &d.join("copie")).unwrap();
    assert_eq!(std::fs::read(d.join("copie")).unwrap(), b"{\"a\":1}");
    let e = Curl
        .text(&format!("file://{}", d.join("lipsa").display()))
        .unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-012");
}
