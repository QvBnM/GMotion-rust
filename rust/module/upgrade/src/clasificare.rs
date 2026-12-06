//! Clasificarea obiectelor la upgrade: MARTOR (productia inainte) fata de
//! UPGRADE (dupa deployer).
//!
//! **Se strica astfel:** o personalizare suprascrisa iese „standard" si se
//! pierde in productie (grav), sau un obiect standard iese „custom" (zgomot).
//! Textul se compara prin normalizarea din `core`, aceeasi ca in lista
//! modulului 1: un al doilea fel de a spune „identic" ar fi bug-ul din v3.4.

use std::collections::{BTreeMap, BTreeSet};

use gmotion_core::{amprenta_comentarii, hinturi, normalizeaza};
use gmotion_db::{EvenimentDdl, Obiect};
use serde::{Deserialize, Serialize};

use crate::valuri::{valuri, Praguri, Val};

/// `ProgramName` cu care scrie deployer-ul CharismaERP in
/// `InstallationDataDDLEvents`.
pub const DEPLOYER: &str = "CharismaDatabaseDeployer";

/// Ce s-a intamplat cu un obiect la upgrade. Ordinea e cea din raport:
/// intai ce cere lucru.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Clasa {
    /// Personalizat in MARTOR, rescris de upgrade cu alt text: personalizarea
    /// s-a pierdut si trebuie refacuta peste versiunea noua.
    CustomSuprascris,
    /// Personalizat in MARTOR, lipseste din UPGRADE.
    CustomSters,
    /// Personalizat in MARTOR, acelasi text in UPGRADE: de verificat ca merge
    /// pe schema noua.
    CustomPastrat,
    /// Lipseste din MARTOR, exista in UPGRADE.
    NouInVersiune,
    /// Standard in MARTOR, alt text in UPGRADE: asta e upgrade-ul.
    StandardSchimbat,
    /// Standard in MARTOR, lipseste din UPGRADE.
    StandardSters,
    /// Standard, acelasi text.
    Standard,
}

impl Clasa {
    pub const TOATE: [Clasa; 7] = [
        Clasa::CustomSuprascris,
        Clasa::CustomSters,
        Clasa::CustomPastrat,
        Clasa::NouInVersiune,
        Clasa::StandardSchimbat,
        Clasa::StandardSters,
        Clasa::Standard,
    ];

    /// Eticheta pentru om (textele `cli` raman in romana, ca restul lui).
    pub fn eticheta(self) -> &'static str {
        match self {
            Clasa::CustomSuprascris => "custom suprascris",
            Clasa::CustomSters => "custom sters",
            Clasa::CustomPastrat => "custom pastrat",
            Clasa::NouInVersiune => "nou in versiune",
            Clasa::StandardSchimbat => "standard schimbat",
            Clasa::StandardSters => "standard sters",
            Clasa::Standard => "standard",
        }
    }

    /// Cere o decizie de la om.
    pub fn cere_lucru(self) -> bool {
        matches!(
            self,
            Clasa::CustomSuprascris | Clasa::CustomSters | Clasa::CustomPastrat
        )
    }
}

/// Un obiect, cu clasa si motivele ei.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rand {
    /// `schema.nume`, cum e scris in baza in care exista (MARTOR intai).
    pub id: String,
    pub tip: String,
    pub clasa: Clasa,
    /// De ce, in cuvinte, in ordinea in care s-a decis.
    pub motive: Vec<String>,
    pub modificat_martor: Option<String>,
    pub modificat_upgrade: Option<String>,
    /// Programele care apar in evenimentele DDL din UPGRADE si nu in MARTOR,
    /// pentru obiectul asta (de obicei deployer-ul).
    pub programe_noi: Vec<String>,
}

/// Rezultatul analizei.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analiza {
    pub praguri: Praguri,
    pub valuri_martor: Vec<Val>,
    pub valuri_upgrade: Vec<Val>,
    /// Valurile din MARTOR socotite **de personalizare**, nu de instalare:
    /// evenimentele DDL arata ca obiectele lor n-au fost atinse de deployer.
    pub valuri_custom_martor: Vec<usize>,
    /// Baza are tabela de audit DDL (cel putin un eveniment).
    pub evenimente_martor: bool,
    pub evenimente_upgrade: bool,
    /// Obiecte de replicare (`syncobj`, `SYNC_HO_TO`) lasate pe dinafara.
    pub excluse_replicare: usize,
    /// Obiecte din MARTOR fara data de modificare (instantaneu vechi).
    pub fara_data: usize,
    /// In ordinea claselor, apoi a numelui.
    pub randuri: Vec<Rand>,
}

impl Analiza {
    /// Cate obiecte are fiecare clasa, in ordinea din raport (si cele cu 0).
    pub fn numaratoare(&self) -> Vec<(Clasa, usize)> {
        Clasa::TOATE
            .iter()
            .map(|&c| (c, self.randuri.iter().filter(|r| r.clasa == c).count()))
            .collect()
    }

    /// Conflictele: personalizarile suprascrise, de refacut.
    pub fn conflicte(&self) -> impl Iterator<Item = &Rand> {
        self.randuri
            .iter()
            .filter(|r| r.clasa == Clasa::CustomSuprascris)
    }
}

/// Doar ce se compara ca text (proceduri, view-uri, functii, triggere), ca in
/// scriptul de mana (`type not in ('U', ...)`), si fara replicare.
fn de_analizat(o: &Obiect) -> bool {
    gmotion_core::TIPURI_OBIECTE.contains(&o.tip.as_str())
}

fn e_replicare(o: &Obiect) -> bool {
    let n = o.nume.to_lowercase();
    n.contains("syncobj") || n.contains("sync_ho_to")
}

/// Numele din `ObjectName`, fara schema si fara paranteze, mic.
fn cheie_eveniment(obiect: &str) -> String {
    let fara_schema = obiect.rsplit('.').next().unwrap_or(obiect);
    fara_schema
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_lowercase()
}

/// Nume mic -> programele care l-au atins. Pe nume, nu pe `schema.nume`:
/// tabela de audit nu are schema stiuta. Doua obiecte cu acelasi nume in
/// scheme diferite impart deci programele (rar in CharismaERP, notat).
fn programe(ev: &[EvenimentDdl]) -> BTreeMap<String, BTreeSet<String>> {
    let mut m: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for e in ev {
        m.entry(cheie_eveniment(&e.obiect))
            .or_default()
            .insert(e.program.trim().to_string());
    }
    m
}

fn e_deployer(program: &str) -> bool {
    program.trim().eq_ignore_ascii_case(DEPLOYER)
}

fn cheie(o: &Obiect) -> String {
    o.id().to_lowercase()
}

/// Analiza completa. `martor` / `upgrade` sunt obiectele celor doua baze,
/// cum le da `SursaObiecte::obiecte`; evenimentele, din `evenimente_ddl`.
///
/// Un obiect din MARTOR e **personalizat** daca:
/// 1. ultima lui modificare nu cade intr-un val de instalare (`valuri`);
///    un val ale carui obiecte n-au, in majoritate, deployer-ul in evenimente
///    e val de personalizare (un pachet de scripturi al consultantului), nu
///    de instalare — evenimentele bat euristica;
/// 2. si evenimentele nu spun ca l-a atins **doar** deployer-ul.
///
/// Fara data si fara evenimente nu se poate spune: obiectul ramane standard,
/// iar `fara_data` numara cate sunt, ca raportul sa avertizeze.
pub fn analizeaza(
    martor: &[Obiect],
    ev_martor: &[EvenimentDdl],
    upgrade: &[Obiect],
    ev_upgrade: &[EvenimentDdl],
    p: &Praguri,
) -> Analiza {
    let mut excluse = 0usize;
    let mut filtreaza = |obiecte: &[Obiect]| -> BTreeMap<String, Obiect> {
        let mut m = BTreeMap::new();
        for o in obiecte.iter().filter(|o| de_analizat(o)) {
            if e_replicare(o) {
                excluse += 1;
                continue;
            }
            m.insert(cheie(o), o.clone());
        }
        m
    };
    let m = filtreaza(martor);
    let u = filtreaza(upgrade);
    let prog_m = programe(ev_martor);
    let prog_u = programe(ev_upgrade);

    let valuri_martor = valuri(m.values().filter_map(|o| o.modificat.as_deref()), p);
    let valuri_upgrade = valuri(u.values().filter_map(|o| o.modificat.as_deref()), p);

    // valurile de personalizare: cu evenimente, majoritatea obiectelor lor
    // n-au deployer-ul printre programe
    let valuri_custom_martor: Vec<usize> = if prog_m.is_empty() {
        Vec::new()
    } else {
        valuri_martor
            .iter()
            .enumerate()
            .filter(|(_, v)| {
                let in_val: Vec<&Obiect> = m
                    .values()
                    .filter(|o| o.modificat.as_deref().is_some_and(|d| v.contine(d)))
                    .collect();
                let cu_deployer = in_val
                    .iter()
                    .filter(|o| {
                        prog_m
                            .get(&o.nume.to_lowercase())
                            .is_some_and(|ps| ps.iter().any(|x| e_deployer(x)))
                    })
                    .count();
                cu_deployer * 2 < in_val.len()
            })
            .map(|(i, _)| i)
            .collect()
    };

    let mut fara_data = 0usize;
    let mut randuri = Vec::with_capacity(m.len() + u.len());

    for (k, om) in &m {
        let mut motive = Vec::new();
        let progs = prog_m.get(&om.nume.to_lowercase());
        let val = om
            .modificat
            .as_deref()
            .and_then(|d| valuri_martor.iter().position(|v| v.contine(d)));
        let custom = match (om.modificat.as_deref(), val) {
            (Some(_), Some(i)) if !valuri_custom_martor.contains(&i) => {
                let v = &valuri_martor[i];
                motive.push(format!(
                    "ultima modificare in valul de instalare {} - {} ({} obiecte)",
                    v.inceput, v.sfarsit, v.obiecte
                ));
                false
            }
            (Some(d), val) => {
                if let Some(i) = val {
                    let v = &valuri_martor[i];
                    motive.push(format!(
                        "modificat pe {d}, in valul {} - {} pe care evenimentele il arata de personalizare",
                        v.inceput, v.sfarsit
                    ));
                } else {
                    motive.push(format!("modificat pe {d}, in afara valurilor de instalare"));
                }
                match progs {
                    Some(ps) if !ps.is_empty() && ps.iter().all(|x| e_deployer(x)) => {
                        motive.push("dar evenimentele DDL arata doar deployer-ul".into());
                        false
                    }
                    Some(ps) if !ps.is_empty() => {
                        let altele: Vec<&str> = ps
                            .iter()
                            .filter(|x| !e_deployer(x))
                            .map(String::as_str)
                            .collect();
                        motive.push(format!("atins de: {}", altele.join(", ")));
                        true
                    }
                    _ => true,
                }
            }
            (None, _) => match progs {
                Some(ps) if ps.iter().any(|x| !e_deployer(x)) => {
                    let altele: Vec<&str> = ps
                        .iter()
                        .filter(|x| !e_deployer(x))
                        .map(String::as_str)
                        .collect();
                    motive.push(format!("fara data; atins de: {}", altele.join(", ")));
                    true
                }
                _ => {
                    fara_data += 1;
                    motive.push(
                        "fara data de modificare si fara evenimente: nu se poate spune".into(),
                    );
                    false
                }
            },
        };

        let programe_noi = programe_noi(&prog_m, &prog_u, &om.nume);
        let (clasa, modificat_upgrade) = match u.get(k) {
            None => {
                motive.push("lipseste din UPGRADE".into());
                (
                    if custom {
                        Clasa::CustomSters
                    } else {
                        Clasa::StandardSters
                    },
                    None,
                )
            }
            Some(ou) => {
                let acelasi_text = acelasi_text(om, ou);
                let data_schimbata = om.modificat.is_some()
                    && ou.modificat.is_some()
                    && om.modificat != ou.modificat;
                if !programe_noi.is_empty() {
                    motive.push(format!("atins in upgrade de: {}", programe_noi.join(", ")));
                } else if data_schimbata {
                    motive.push(format!(
                        "rescris in UPGRADE pe {}",
                        ou.modificat.as_deref().unwrap_or_default()
                    ));
                }
                motive.push(
                    if acelasi_text {
                        "acelasi text in UPGRADE"
                    } else {
                        "alt text in UPGRADE"
                    }
                    .into(),
                );
                let clasa = match (custom, acelasi_text) {
                    (true, false) => Clasa::CustomSuprascris,
                    (true, true) => Clasa::CustomPastrat,
                    (false, false) => Clasa::StandardSchimbat,
                    (false, true) => Clasa::Standard,
                };
                (clasa, ou.modificat.clone())
            }
        };
        randuri.push(Rand {
            id: om.id(),
            tip: om.tip.clone(),
            clasa,
            motive,
            modificat_martor: om.modificat.clone(),
            modificat_upgrade,
            programe_noi,
        });
    }

    for (k, ou) in &u {
        if m.contains_key(k) {
            continue;
        }
        let programe_noi = programe_noi(&prog_m, &prog_u, &ou.nume);
        let mut motive = vec!["lipseste din MARTOR".to_string()];
        if !programe_noi.is_empty() {
            motive.push(format!("creat de: {}", programe_noi.join(", ")));
        }
        randuri.push(Rand {
            id: ou.id(),
            tip: ou.tip.clone(),
            clasa: Clasa::NouInVersiune,
            motive,
            modificat_martor: None,
            modificat_upgrade: ou.modificat.clone(),
            programe_noi,
        });
    }

    randuri.sort_by(|a, b| {
        a.clasa
            .cmp(&b.clasa)
            .then_with(|| a.id.to_lowercase().cmp(&b.id.to_lowercase()))
    });
    tracing::info!(
        target: "gmotion::upgrade",
        obiecte = randuri.len(),
        conflicte = randuri.iter().filter(|r| r.clasa == Clasa::CustomSuprascris).count(),
        valuri_martor = valuri_martor.len(),
        "analiza de upgrade"
    );
    Analiza {
        praguri: *p,
        valuri_martor,
        valuri_upgrade,
        valuri_custom_martor,
        evenimente_martor: !prog_m.is_empty(),
        evenimente_upgrade: !prog_u.is_empty(),
        excluse_replicare: excluse,
        fara_data,
        randuri,
    }
}

fn programe_noi(
    prog_m: &BTreeMap<String, BTreeSet<String>>,
    prog_u: &BTreeMap<String, BTreeSet<String>>,
    nume: &str,
) -> Vec<String> {
    let k = nume.to_lowercase();
    let gol = BTreeSet::new();
    let vechi = prog_m.get(&k).unwrap_or(&gol);
    prog_u
        .get(&k)
        .map(|ps| ps.difference(vechi).cloned().collect())
        .unwrap_or_default()
}

/// „Acelasi text", cu regula listei modulului 1 (`diff-obiecte`): textul
/// normalizat, hinturile de blocare, comentariile si setarile de creare
/// (cand se stiu de ambele parti). Altfel un obiect schimbat doar intr-un
/// comentariu era „pastrat" aici si „modificat" in lista (etapa 40).
fn acelasi_text(a: &Obiect, b: &Obiect) -> bool {
    normalizeaza(&a.definitie) == normalizeaza(&b.definitie)
        && hinturi(&a.definitie) == hinturi(&b.definitie)
        && amprenta_comentarii(&a.definitie) == amprenta_comentarii(&b.definitie)
        && match (a.setari, b.setari) {
            (Some(x), Some(y)) => x == y,
            _ => true,
        }
}

#[cfg(test)]
mod teste {
    use super::*;

    fn ob(nume: &str, corp: &str, modificat: Option<&str>) -> Obiect {
        Obiect {
            schema: "dbo".into(),
            nume: nume.into(),
            tip: "P".into(),
            definitie: format!("CREATE PROCEDURE dbo.{nume} AS\n{corp}"),
            setari: None,
            modificat: modificat.map(str::to_string),
            creat: None,
        }
    }

    fn ev(obiect: &str, program: &str) -> EvenimentDdl {
        EvenimentDdl {
            obiect: obiect.into(),
            program: program.into(),
        }
    }

    /// Un val de instalare de `n` obiecte standard, la o secunda unul de altul,
    /// incepand cu 2023-03-29 11:32:00.
    fn val_instalare(n: usize) -> Vec<Obiect> {
        (0..n)
            .map(|i| {
                ob(
                    &format!("pStd{i:03}"),
                    "SELECT 1",
                    Some(&format!("2023-03-29 11:{:02}:{:02}", 32 + i / 60, i % 60)),
                )
            })
            .collect()
    }

    /// Praguri mici, ca testele sa ramana citibile.
    fn p() -> Praguri {
        Praguri {
            minim_obiecte: 5,
            gol_maxim_s: 120,
        }
    }

    fn clasa(a: &Analiza, id: &str) -> Clasa {
        a.randuri
            .iter()
            .find(|r| r.id == id)
            .unwrap_or_else(|| panic!("{id} lipseste"))
            .clasa
    }

    /// Cazul pentru care exista modulul: un obiect personalizat de client,
    /// rescris de deployer, iese conflict. Un obiect standard rescris de
    /// deployer nu iese.
    #[test]
    fn personalizarea_suprascrisa_de_deployer_e_conflict() {
        let mut martor = val_instalare(10);
        martor.push(ob(
            "pClient",
            "SELECT 'personalizat'",
            Some("2024-06-11 09:15:00"),
        ));
        let mut upgrade: Vec<Obiect> = martor.clone();
        // deployer-ul rescrie pClient si pStd003, in alt val
        for o in upgrade.iter_mut() {
            if o.nume == "pClient" || o.nume == "pStd003" {
                o.definitie = format!(
                    "CREATE PROCEDURE dbo.{} AS\nSELECT 'versiunea noua'",
                    o.nume
                );
                o.modificat = Some("2026-12-01 10:00:00".into());
            }
        }
        let a = analizeaza(&martor, &[], &upgrade, &[], &p());
        assert_eq!(clasa(&a, "dbo.pClient"), Clasa::CustomSuprascris);
        assert_eq!(clasa(&a, "dbo.pStd003"), Clasa::StandardSchimbat);
        assert_eq!(clasa(&a, "dbo.pStd000"), Clasa::Standard);
        assert_eq!(a.conflicte().count(), 1);
        // conflictele sunt primele in raport
        assert_eq!(a.randuri[0].id, "dbo.pClient");
        assert_eq!(a.valuri_martor.len(), 1);
    }

    /// Aceeasi regula ca lista modulului 1: un comentariu, un hint sau o
    /// setare de creare schimbata nu mai e „acelasi text"; spatiile, da.
    #[test]
    fn acelasi_text_e_cel_din_lista_modulului_1() {
        let mut martor = val_instalare(6);
        for n in ["pComentariu", "pHint", "pSetari", "pSpatii"] {
            martor.push(ob(n, "SELECT a FROM t", Some("2024-01-01 08:00:00")));
        }
        let mut upgrade = martor.clone();
        for o in upgrade.iter_mut() {
            let corp = match o.nume.as_str() {
                "pComentariu" => "SELECT a FROM t -- 4.12",
                "pHint" => "SELECT a FROM t WITH (NOLOCK)",
                "pSpatii" => "SELECT   a\nFROM t",
                _ => continue,
            };
            o.definitie = format!("CREATE PROCEDURE dbo.{} AS\n{corp}", o.nume);
        }
        let setari = |q| {
            Some(gmotion_db::Setari {
                ansi_nulls: true,
                quoted_identifier: q,
            })
        };
        martor
            .iter_mut()
            .filter(|o| o.nume == "pSetari")
            .for_each(|o| o.setari = setari(true));
        upgrade
            .iter_mut()
            .filter(|o| o.nume == "pSetari")
            .for_each(|o| o.setari = setari(false));
        let a = analizeaza(&martor, &[], &upgrade, &[], &p());
        assert_eq!(clasa(&a, "dbo.pComentariu"), Clasa::CustomSuprascris);
        assert_eq!(clasa(&a, "dbo.pHint"), Clasa::CustomSuprascris);
        assert_eq!(clasa(&a, "dbo.pSetari"), Clasa::CustomSuprascris);
        assert_eq!(clasa(&a, "dbo.pSpatii"), Clasa::CustomPastrat);
    }

    #[test]
    fn personalizarea_neatinsa_e_pastrata_iar_cea_stearsa_e_semnalata() {
        let mut martor = val_instalare(6);
        martor.push(ob("pPastrat", "SELECT 1", Some("2024-01-01 08:00:00")));
        martor.push(ob("pSters", "SELECT 2", Some("2024-02-01 08:00:00")));
        let upgrade: Vec<Obiect> = martor
            .iter()
            .filter(|o| o.nume != "pSters" && o.nume != "pStd005")
            .cloned()
            .collect();
        let a = analizeaza(&martor, &[], &upgrade, &[], &p());
        assert_eq!(clasa(&a, "dbo.pPastrat"), Clasa::CustomPastrat);
        assert_eq!(clasa(&a, "dbo.pSters"), Clasa::CustomSters);
        assert_eq!(clasa(&a, "dbo.pStd005"), Clasa::StandardSters);
    }

    #[test]
    fn obiectul_nou_din_versiune_e_informativ() {
        let martor = val_instalare(5);
        let mut upgrade = martor.clone();
        upgrade.push(ob("pNou", "SELECT 3", Some("2026-12-01 10:00:00")));
        let ev_u = [ev("pNou", DEPLOYER)];
        let a = analizeaza(&martor, &[], &upgrade, &ev_u, &p());
        let r = a.randuri.iter().find(|r| r.id == "dbo.pNou").unwrap();
        assert_eq!(r.clasa, Clasa::NouInVersiune);
        assert_eq!(r.programe_noi, vec![DEPLOYER.to_string()]);
    }

    /// Diferentele pe care normalizarea le ignora (spatii, majuscule) nu fac
    /// dintr-o personalizare pastrata un conflict.
    #[test]
    fn textul_se_compara_prin_normalizarea_din_core() {
        let martor = vec![ob(
            "pClient",
            "SELECT a FROM t",
            Some("2024-06-11 09:15:00"),
        )];
        let mut upgrade = martor.clone();
        upgrade[0].definitie = "create procedure dbo.pClient as\n  select a   from t".into();
        upgrade[0].modificat = Some("2026-12-01 10:00:00".into());
        let a = analizeaza(&martor, &[], &upgrade, &[], &p());
        assert_eq!(clasa(&a, "dbo.pClient"), Clasa::CustomPastrat);
    }

    /// Evenimentele bat euristica: un obiect modificat in afara valurilor,
    /// dar atins doar de deployer, e standard.
    #[test]
    fn atins_doar_de_deployer_nu_e_personalizare() {
        let martor = vec![
            ob("pHotfix", "SELECT 1", Some("2024-06-11 09:15:00")),
            ob("pClient", "SELECT 1", Some("2024-06-12 09:15:00")),
        ];
        let ev_m = [
            ev("pHotfix", DEPLOYER),
            ev("pClient", DEPLOYER),
            ev(
                "dbo.pClient",
                "Microsoft SQL Server Management Studio - Query",
            ),
        ];
        let mut upgrade = martor.clone();
        for o in upgrade.iter_mut() {
            o.definitie.push_str("\nSELECT 2");
        }
        let a = analizeaza(&martor, &ev_m, &upgrade, &[], &p());
        assert_eq!(clasa(&a, "dbo.pHotfix"), Clasa::StandardSchimbat);
        assert_eq!(clasa(&a, "dbo.pClient"), Clasa::CustomSuprascris);
        let r = a.randuri.iter().find(|r| r.id == "dbo.pClient").unwrap();
        assert!(r.motive.iter().any(|m| m.contains("Management Studio")));
    }

    /// Un pachet de personalizari rulat deodata face un val; daca obiectele
    /// lui n-au deployer-ul in evenimente, valul e de personalizare.
    #[test]
    fn valul_fara_deployer_in_evenimente_e_de_personalizare() {
        let martor = val_instalare(6);
        let ev_m: Vec<EvenimentDdl> = martor.iter().map(|o| ev(&o.nume, "SQLCMD")).collect();
        let mut upgrade = martor.clone();
        upgrade[0].definitie.push_str("\nSELECT 'nou'");
        let a = analizeaza(&martor, &ev_m, &upgrade, &[], &p());
        assert_eq!(a.valuri_custom_martor, vec![0]);
        assert_eq!(clasa(&a, "dbo.pStd000"), Clasa::CustomSuprascris);
        assert_eq!(clasa(&a, "dbo.pStd001"), Clasa::CustomPastrat);

        // acelasi val, cu deployer-ul la majoritate: instalare
        let ev_m: Vec<EvenimentDdl> = martor.iter().map(|o| ev(&o.nume, DEPLOYER)).collect();
        let a = analizeaza(&martor, &ev_m, &upgrade, &[], &p());
        assert!(a.valuri_custom_martor.is_empty());
        assert_eq!(clasa(&a, "dbo.pStd000"), Clasa::StandardSchimbat);
    }

    #[test]
    fn fara_data_si_fara_evenimente_ramane_standard_si_se_numara() {
        let martor = vec![ob("pVechi", "SELECT 1", None)];
        let mut upgrade = martor.clone();
        upgrade[0].definitie.push_str("\nSELECT 2");
        let a = analizeaza(&martor, &[], &upgrade, &[], &p());
        assert_eq!(clasa(&a, "dbo.pVechi"), Clasa::StandardSchimbat);
        assert_eq!(a.fara_data, 1);

        // fara data, dar evenimentele arata alt program: personalizare
        let ev_m = [ev("pVechi", "SSMS")];
        let a = analizeaza(&martor, &ev_m, &upgrade, &[], &p());
        assert_eq!(clasa(&a, "dbo.pVechi"), Clasa::CustomSuprascris);
        assert_eq!(a.fara_data, 0);
    }

    #[test]
    fn replicarea_si_tabelele_ies_din_analiza() {
        let mut martor = vec![
            ob("MSmerge_syncobj_1", "SELECT 1", Some("2024-01-01 00:00:00")),
            ob("sp_SYNC_HO_TO_X", "SELECT 1", Some("2024-01-01 00:00:00")),
        ];
        let mut tabel = ob("Document", "", Some("2024-01-01 00:00:00"));
        tabel.tip = "U".into();
        martor.push(tabel);
        let a = analizeaza(&martor, &[], &[], &[], &p());
        assert!(a.randuri.is_empty());
        assert_eq!(a.excluse_replicare, 2);
    }

    /// Numele se potrivesc fara sa conteze majusculele, intre baze si in
    /// evenimente (`[dbo].[pX]`).
    #[test]
    fn numele_se_potrivesc_fara_majuscule_si_cu_schema_in_evenimente() {
        let martor = vec![ob("pClient", "SELECT 1", Some("2024-06-11 09:15:00"))];
        let mut upgrade = vec![ob("PCLIENT", "SELECT 2", Some("2026-12-01 10:00:00"))];
        upgrade[0].schema = "DBO".into();
        let ev_u = [ev("[dbo].[PClient]", DEPLOYER)];
        let a = analizeaza(&martor, &[], &upgrade, &ev_u, &p());
        assert_eq!(a.randuri.len(), 1);
        assert_eq!(a.randuri[0].clasa, Clasa::CustomSuprascris);
        assert_eq!(a.randuri[0].programe_noi, vec![DEPLOYER.to_string()]);
    }

    #[test]
    fn numaratoarea_acopera_toate_clasele_in_ordine() {
        let a = analizeaza(&[], &[], &[], &[], &p());
        let n = a.numaratoare();
        assert_eq!(n.len(), 7);
        assert_eq!(n[0].0, Clasa::CustomSuprascris);
        assert!(n.iter().all(|(_, k)| *k == 0));
        assert!(Clasa::CustomSuprascris.cere_lucru());
        assert!(!Clasa::Standard.cere_lucru());
        assert_eq!(Clasa::CustomSuprascris.eticheta(), "custom suprascris");
    }

    #[test]
    fn analiza_se_serializeaza_cu_nume_stabile() {
        let martor = vec![ob("pClient", "SELECT 1", Some("2024-06-11 09:15:00"))];
        let a = analizeaza(&martor, &[], &[], &[], &p());
        let j = serde_json::to_string(&a).unwrap();
        assert!(j.contains("\"custom_sters\""), "{j}");
    }
}
