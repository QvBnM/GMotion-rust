//! Pachetul pentru productie: pasii upgrade-ului in ordinea din ghid, ca
//! fisiere, plus lista de bifat si manifestul cu amprente.
//!
//! **Se strica astfel:** un script ruleaza pe alta baza decat productia (de
//! aia `USE` + garda `DB_NAME()` in fiecare), un pas se pierde sau se
//! inverseaza (ordinea e fixa, din ghid), un fisier e schimbat intre UPGRADE
//! si productie fara sa se stie (amprentele din manifest). Modulul nu scrie pe
//! disc: intoarce fisierele, iar `cli` le scrie.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::clasificare::{Analiza, Clasa};
use crate::verificari::{ORDINE_PRIMUL, PORT_LICENTA, TABELE_TRIGGERE};

/// Versiunea formatului manifestului.
pub const VERSIUNE_MANIFEST: u32 = 1;

/// Numele manifestului in directorul pachetului.
pub const MANIFEST: &str = "manifest.json";

/// Directorul pasului cu obiectele refacute (scris de deploy-ul modulului 1).
pub const DIR_REFACUTE: &str = "09-obiecte-refacute";

/// Directorul pasului cu scripturile clientului.
pub const DIR_SCRIPTURI: &str = "10-scripturi-client";

/// BOM UTF-8: fara el, `sqlcmd` citeste scriptul in pagina de cod OEM.
const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// Un fisier al pachetului, cu calea relativa la director (`/` ca separator).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fisier {
    pub cale: String,
    pub octeti: Vec<u8>,
}

/// Ce fel de pas e.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FelPas {
    /// Facut de om, in afara GMotion (deployer, installer...).
    Manual,
    /// Un script SQL (sau mai multe) de rulat pe productie.
    Script,
    /// O verificare cu GMotion.
    Verificare,
}

/// Un fisier din manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FisierManifest {
    pub cale: String,
    pub sha256: String,
}

/// Un pas din manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasManifest {
    pub numar: usize,
    pub titlu: String,
    pub fel: FelPas,
    #[serde(default)]
    pub fisiere: Vec<FisierManifest>,
}

/// Manifestul pachetului: ce contine, in ce ordine, cu ce amprente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub versiune: u32,
    pub generat_de: String,
    pub creat: String,
    pub martor: String,
    pub upgrade: String,
    pub productie: String,
    pub pasi: Vec<PasManifest>,
    /// Personalizarile suprascrise de upgrade si ce s-a facut cu ele.
    pub refacute: Vec<String>,
    pub nerefacute: Vec<String>,
    pub pastrate_versiune_noua: Vec<String>,
}

/// Ce intra in pachet.
#[derive(Debug, Clone)]
pub struct IntrarePachet<'a> {
    pub martor: &'a str,
    pub upgrade: &'a str,
    pub productie: &'a str,
    pub analiza: &'a Analiza,
    /// Gazda License Server-ului (`host` sau `host:port`); `None` = pasul cu
    /// scriptul de licenta lipseste.
    pub licenta: Option<&'a str>,
    /// Fisierele scrise de deploy-ul modulului 1 pentru obiectele refacute,
    /// cu calea relativa la `DIR_REFACUTE`.
    pub fisiere_refacute: Vec<Fisier>,
    /// Personalizarile suprascrise care au text final in editor.
    pub refacute: Vec<String>,
    /// Cele al caror text final e chiar versiunea noua (decizie in editor).
    pub pastrate_versiune_noua: Vec<String>,
    /// Scripturile clientului: numele fisierului si octetii, in ordinea in
    /// care se ruleaza.
    pub scripturi: Vec<(String, Vec<u8>)>,
    pub creat: &'a str,
    pub generat_de: &'a str,
}

/// Pachetul: fisierele (manifestul inclus) si manifestul ca structura.
#[derive(Debug, Clone)]
pub struct Pachet {
    pub fisiere: Vec<Fisier>,
    pub manifest: Manifest,
}

/// `[nume]`, cu `]` dublat.
fn paranteze(nume: &str) -> String {
    format!("[{}]", nume.replace(']', "]]"))
}

/// Literal `N'...'`, cu `'` dublat.
fn literal(text: &str) -> String {
    format!("N'{}'", text.replace('\'', "''"))
}

/// Text pus intr-un comentariu `--`: fara caractere de control, ca un nume
/// cu linie noua sa nu iasa din comentariu in cod.
fn in_comentariu(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// SHA-256 hex, pe octeti.
pub fn amprenta(octeti: &[u8]) -> String {
    hex::encode(Sha256::digest(octeti))
}

/// Un nume de fisier sigur pe Windows si Linux: litere, cifre, `.`, `-`,
/// `_`; restul devine `_`. Nu poate forma o cale.
fn nume_sigur(nume: &str) -> String {
    let s: String = nume
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let s = s.trim_matches('.').to_string();
    if s.is_empty() {
        "script.sql".into()
    } else {
        s
    }
}

/// Un script SQL al pachetului: antet, `USE` + garda, corp, `SET NOEXEC
/// OFF`. Garda e aceeasi ca in deploy-ul modulului 1 (`du_te_in_baza`):
/// numele bazei intra ca argument al lui `RAISERROR`, nu in mesaj, ca un `%`
/// sa nu fie citit ca format.
fn script(intrare: &IntrarePachet, numar: usize, titlu: &str, corp: &str) -> Vec<u8> {
    let p = intrare.productie;
    let text = format!(
        "-- {gen}: pachet de upgrade pentru {pc} (MARTOR {m}, UPGRADE {u}), pasul {numar}: {titlu}\n\
         -- generat {creat}. Ruleaza in SSMS sau cu: sqlcmd -b -i <fisier>\n\
         SET NOEXEC OFF;\nGO\n\
         USE {baza};\nGO\n\
         IF DB_NAME() <> {lit}\n\
         BEGIN\n    \
             RAISERROR(N'GMotion: nu s-a putut intra in baza %s; nu se executa nimic.', 16, 1, {lit});\n    \
             SET NOEXEC ON;\n\
         END\nGO\n\n\
         {corp}\n\
         SET NOEXEC OFF;\nGO\n",
        gen = in_comentariu(intrare.generat_de),
        pc = in_comentariu(p),
        m = in_comentariu(intrare.martor),
        u = in_comentariu(intrare.upgrade),
        creat = in_comentariu(intrare.creat),
        baza = paranteze(p),
        lit = literal(p),
    );
    let mut out = BOM.to_vec();
    out.extend_from_slice(text.replace('\n', "\r\n").as_bytes());
    out
}

fn corp_triggere(actiune: &str) -> String {
    TABELE_TRIGGERE
        .iter()
        .map(|t| format!("{actiune} TRIGGER ALL ON dbo.{};\nGO\n", paranteze(t)))
        .collect()
}

fn corp_ordine() -> String {
    ORDINE_PRIMUL
        .iter()
        .map(|(nume, fel)| {
            let complet = format!("dbo.{nume}");
            format!(
                "IF OBJECT_ID({lit}, N'TR') IS NOT NULL\n    \
                 EXEC sp_settriggerorder @triggername = {lit}, @order = 'First', @stmttype = '{fel}';\nGO\n",
                lit = literal(&complet)
            )
        })
        .collect()
}

/// `host` -> `host:15151`; `host:port` ramane.
fn valoare_licenta(gazda: &str) -> String {
    let g = gazda.trim();
    if g.contains(':') {
        g.to_string()
    } else {
        format!("{g}:{PORT_LICENTA}")
    }
}

fn corp_licenta(gazda: &str) -> String {
    format!(
        "DECLARE @valoare nvarchar(266) = {};\n\
         IF EXISTS (SELECT 1 FROM sys.extended_properties WHERE class = 0 AND name = N'LicensingServer')\n    \
             EXEC sp_dropextendedproperty @name = N'LicensingServer';\n\
         EXEC sp_addextendedproperty @name = N'LicensingServer', @value = @valoare;\nGO\n",
        literal(&valoare_licenta(gazda))
    )
}

fn ids(a: &Analiza, c: Clasa) -> Vec<String> {
    a.randuri
        .iter()
        .filter(|r| r.clasa == c)
        .map(|r| r.id.clone())
        .collect()
}

/// Construieste pachetul. Ordinea pasilor e cea din ghidul de upgrade CORE;
/// numerele de fisier sunt fixe (un pas care lipseste lasa un gol), ca doua
/// pachete sa se poata compara.
pub fn construieste(intrare: &IntrarePachet) -> Pachet {
    let a = intrare.analiza;
    let p = intrare.productie;
    let mut fisiere: Vec<Fisier> = Vec::new();
    let mut pasi: Vec<PasManifest> = Vec::new();
    let mut adauga = |numar: usize, titlu: &str, fel: FelPas, fs: Vec<Fisier>| {
        let fisiere_m = fs
            .iter()
            .map(|f| FisierManifest {
                cale: f.cale.clone(),
                sha256: amprenta(&f.octeti),
            })
            .collect();
        fisiere.extend(fs);
        pasi.push(PasManifest {
            numar,
            titlu: titlu.to_string(),
            fel,
            fisiere: fisiere_m,
        });
    };

    adauga(
        1,
        "Backup la productie si scriptarea job-urilor",
        FelPas::Manual,
        vec![],
    );
    adauga(
        2,
        "Dezactiveaza triggerele de pe Document / DocumentDetail",
        FelPas::Script,
        vec![Fisier {
            cale: "02-dezactiveaza-triggere.sql".into(),
            octeti: script(
                intrare,
                2,
                "dezactiveaza triggerele de pe Document / DocumentDetail",
                &corp_triggere("DISABLE"),
            ),
        }],
    );
    adauga(
        3,
        "CharismaDatabaseDeployer pe productie, cu modificarile salvate la UPGRADE (ca administrator)",
        FelPas::Manual,
        vec![],
    );
    adauga(
        4,
        "Reactiveaza triggerele de pe Document / DocumentDetail",
        FelPas::Script,
        vec![Fisier {
            cale: "04-activeaza-triggere.sql".into(),
            octeti: script(
                intrare,
                4,
                "reactiveaza triggerele de pe Document / DocumentDetail",
                &corp_triggere("ENABLE"),
            ),
        }],
    );
    adauga(
        5,
        "Charisma.ERP.Installer, CharismaERPLicSrv, FingerPrintTool si licenta XML, ERP System Configurator (MAIN: Data, Reports), restart servicii",
        FelPas::Manual,
        vec![],
    );
    if let Some(g) = intrare.licenta {
        adauga(
            6,
            "LicensingServer pe baza de productie",
            FelPas::Script,
            vec![Fisier {
                cale: "06-licenta.sql".into(),
                octeti: script(
                    intrare,
                    6,
                    "LicensingServer pe baza de productie",
                    &corp_licenta(g),
                ),
            }],
        );
    }
    adauga(
        7,
        "Tool-ul de migrare a tranzactiilor: intai Run SQL TEXT, apoi Run SQL OBJECT",
        FelPas::Manual,
        vec![],
    );
    adauga(
        8,
        "Ordinea triggerelor (11_trigger_order)",
        FelPas::Script,
        vec![Fisier {
            cale: "08-ordine-triggere.sql".into(),
            octeti: script(
                intrare,
                8,
                "ordinea triggerelor (11_trigger_order)",
                &corp_ordine(),
            ),
        }],
    );
    if !intrare.fisiere_refacute.is_empty() {
        let fs = intrare
            .fisiere_refacute
            .iter()
            .map(|f| Fisier {
                cale: format!("{DIR_REFACUTE}/{}", f.cale),
                octeti: f.octeti.clone(),
            })
            .collect();
        adauga(
            9,
            "Obiectele personalizate refacute peste versiunea noua (revenirea e in revenire/)",
            FelPas::Script,
            fs,
        );
    }
    if !intrare.scripturi.is_empty() {
        let fs = intrare
            .scripturi
            .iter()
            .enumerate()
            .map(|(i, (nume, octeti))| Fisier {
                cale: format!("{DIR_SCRIPTURI}/{:02}-{}", i + 1, nume_sigur(nume)),
                octeti: octeti.clone(),
            })
            .collect();
        adauga(
            10,
            "Scripturile clientului (planuri de conturi, modele de contare, Document Number Category...), in ordinea numelor",
            FelPas::Script,
            fs,
        );
    }
    adauga(
        11,
        "Verificarea: gmotion upgrade verifica --baza <productie> --porturi <server>",
        FelPas::Verificare,
        vec![],
    );

    let suprascrise = ids(a, Clasa::CustomSuprascris);
    let nerefacute: Vec<String> = suprascrise
        .iter()
        .filter(|id| {
            !intrare
                .refacute
                .iter()
                .chain(&intrare.pastrate_versiune_noua)
                .any(|x| x.eq_ignore_ascii_case(id))
        })
        .cloned()
        .collect();
    let manifest = Manifest {
        versiune: VERSIUNE_MANIFEST,
        generat_de: intrare.generat_de.to_string(),
        creat: intrare.creat.to_string(),
        martor: intrare.martor.to_string(),
        upgrade: intrare.upgrade.to_string(),
        productie: p.to_string(),
        pasi,
        refacute: intrare.refacute.clone(),
        nerefacute,
        pastrate_versiune_noua: intrare.pastrate_versiune_noua.clone(),
    };

    let citeste = citeste(&manifest, a, intrare);
    fisiere.insert(
        0,
        Fisier {
            cale: "00-CITESTE.txt".into(),
            octeti: citeste.into_bytes(),
        },
    );
    // manifestul acopera si lista de bifat (nu insa pe el insusi)
    let mut manifest = manifest;
    manifest.pasi.insert(
        0,
        PasManifest {
            numar: 0,
            titlu: "Lista de bifat".into(),
            fel: FelPas::Manual,
            fisiere: vec![FisierManifest {
                cale: "00-CITESTE.txt".into(),
                sha256: amprenta(&fisiere[0].octeti),
            }],
        },
    );
    let json = serde_json::to_string_pretty(&manifest).unwrap_or_default();
    fisiere.push(Fisier {
        cale: MANIFEST.into(),
        octeti: json.into_bytes(),
    });
    Pachet { fisiere, manifest }
}

/// Lista de bifat, pentru omul care face upgrade-ul pe productie.
fn citeste(m: &Manifest, a: &Analiza, intrare: &IntrarePachet) -> String {
    use std::fmt::Write as _;
    let mut t = String::new();
    let _ = writeln!(t, "Pachet de upgrade CharismaERP CORE - {}", m.generat_de);
    let _ = writeln!(
        t,
        "MARTOR: {}   UPGRADE: {}   Productie: {}   Generat: {}",
        m.martor, m.upgrade, m.productie, m.creat
    );
    t.push('\n');
    t.push_str(
        "Pasii, in ordine. Bifeaza fiecare pas facut. Scripturile se ruleaza in SSMS\n\
         sau cu `sqlcmd -b -i <fisier>` (cu -b, sqlcmd se opreste la prima eroare);\n\
         fiecare intra singur in baza de productie si se opreste daca nu ajunge acolo.\n\n",
    );
    for p in &m.pasi {
        let fel = match p.fel {
            FelPas::Manual => "manual",
            FelPas::Script => "script",
            FelPas::Verificare => "verificare",
        };
        let _ = writeln!(t, "[ ] {:>2}. ({fel}) {}", p.numar, p.titlu);
        for f in &p.fisiere {
            let _ = writeln!(t, "        {}", f.cale);
        }
    }
    if intrare.licenta.is_none() {
        t.push_str(
            "\nPasul 6 (LicensingServer) lipseste: nu s-a dat gazda License Server-ului\n\
             (--licenta) si UPGRADE nu o are. Ruleaza scriptul pentru baza licentiata de mana.\n",
        );
    }

    if intrare.fisiere_refacute.is_empty() {
        t.push_str(
            "\nPasul 9 (obiectele refacute) lipseste: nicio personalizare suprascrisa nu are\n\
             text final in editor, altul decat versiunea noua.\n",
        );
    }

    let suprascrise = ids(a, Clasa::CustomSuprascris);
    let _ = writeln!(
        t,
        "\nPersonalizari suprascrise de upgrade: {}",
        suprascrise.len()
    );
    let lista = |t: &mut String, titlu: &str, v: &[String]| {
        if !v.is_empty() {
            let _ = writeln!(t, "  {titlu} ({}):", v.len());
            for x in v {
                let _ = writeln!(t, "    {x}");
            }
        }
    };
    lista(&mut t, &format!("Refacute, in {DIR_REFACUTE}"), &m.refacute);
    lista(
        &mut t,
        "Pastrate pe versiunea noua (decizie in editor)",
        &m.pastrate_versiune_noua,
    );
    lista(
        &mut t,
        "NEREFACUTE - fara text final in editor. Deschide-le in GMotion (Before = MARTOR, After = UPGRADE) si refa pachetul inainte de productie",
        &m.nerefacute,
    );
    let sterse = ids(a, Clasa::CustomSters);
    if !sterse.is_empty() {
        t.push('\n');
        lista(
            &mut t,
            "Personalizari sterse de upgrade - decide daca se readuc",
            &sterse,
        );
    }
    let pastrate = ids(a, Clasa::CustomPastrat).len();
    if pastrate > 0 {
        let _ = writeln!(
            t,
            "\nPersonalizari neatinse de upgrade: {pastrate}. De verificat ca merg pe schema noua\n\
             (lista: gmotion upgrade analiza --martor {} --upgrade {} --toate).",
            m.martor, m.upgrade
        );
    }
    let _ = writeln!(
        t,
        "\nIntegritatea pachetului, inainte de productie:\n  gmotion upgrade verifica-pachet --director <acest director>"
    );
    t.replace('\n', "\r\n")
}

/// O problema gasita la verificarea unui pachet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "fel", content = "cale")]
pub enum ProblemaPachet {
    /// In manifest, dar lipseste de pe disc.
    Lipsa(String),
    /// Pe disc, cu alta amprenta decat in manifest.
    Schimbat(String),
    /// Pe disc, dar nu e in manifest.
    InPlus(String),
}

/// Compara manifestul cu fisierele gasite (cale relativa -> octeti, fara
/// manifest). Gol = pachetul e exact cum a fost scris.
pub fn verifica_pachet(m: &Manifest, gasite: &BTreeMap<String, Vec<u8>>) -> Vec<ProblemaPachet> {
    let mut out = Vec::new();
    let mut din_manifest = std::collections::BTreeSet::new();
    for f in m.pasi.iter().flat_map(|p| &p.fisiere) {
        din_manifest.insert(f.cale.as_str());
        match gasite.get(&f.cale) {
            None => out.push(ProblemaPachet::Lipsa(f.cale.clone())),
            Some(o) if amprenta(o) != f.sha256 => {
                out.push(ProblemaPachet::Schimbat(f.cale.clone()))
            }
            Some(_) => {}
        }
    }
    for cale in gasite.keys() {
        if cale != MANIFEST && !din_manifest.contains(cale.as_str()) {
            out.push(ProblemaPachet::InPlus(cale.clone()));
        }
    }
    out
}

#[cfg(test)]
mod teste {
    use super::*;
    use crate::{analizeaza, Praguri};
    use gmotion_db::Obiect;

    fn ob(nume: &str, corp: &str, modificat: &str) -> Obiect {
        Obiect {
            schema: "dbo".into(),
            nume: nume.into(),
            tip: "P".into(),
            definitie: format!("CREATE PROCEDURE dbo.{nume} AS {corp}"),
            setari: None,
            modificat: Some(modificat.into()),
            creat: None,
        }
    }

    /// Doua personalizari suprascrise (una refacuta, una nu), una stearsa.
    fn analiza() -> Analiza {
        let martor = vec![
            ob("pRefacut", "SELECT 1", "2024-06-11 09:15:00"),
            ob("pUitat", "SELECT 1", "2024-06-12 09:15:00"),
            ob("pSters", "SELECT 1", "2024-06-13 09:15:00"),
        ];
        let upgrade = vec![
            ob("pRefacut", "SELECT 2", "2026-12-01 10:00:00"),
            ob("pUitat", "SELECT 2", "2026-12-01 10:00:00"),
        ];
        analizeaza(&martor, &[], &upgrade, &[], &Praguri::default())
    }

    fn intrare<'a>(a: &'a Analiza, productie: &'a str) -> IntrarePachet<'a> {
        IntrarePachet {
            martor: "MARTOR_X",
            upgrade: "UPGRADE_X",
            productie,
            analiza: a,
            licenta: Some("CHARISMAERP"),
            fisiere_refacute: vec![Fisier {
                cale: "deploy.sql".into(),
                octeti: b"-- refacut".to_vec(),
            }],
            refacute: vec!["dbo.pRefacut".into()],
            pastrate_versiune_noua: vec![],
            scripturi: vec![
                ("01_update_Attribute.sql".into(), vec![0xFF, 0xFE, b'x', 0]),
                ("02 Modele de contare.sql".into(), b"SELECT 1".to_vec()),
            ],
            creat: "2026-12-06 10:00",
            generat_de: "GMotion 0.1.0",
        }
    }

    fn text(p: &Pachet, cale: &str) -> String {
        let f = p.fisiere.iter().find(|f| f.cale == cale).unwrap();
        String::from_utf8_lossy(&f.octeti).to_string()
    }

    #[test]
    fn pasii_sunt_in_ordinea_din_ghid() {
        let a = analiza();
        let p = construieste(&intrare(&a, "PROD"));
        let numere: Vec<usize> = p.manifest.pasi.iter().map(|x| x.numar).collect();
        assert_eq!(numere, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
        let cai: Vec<&str> = p.fisiere.iter().map(|f| f.cale.as_str()).collect();
        assert_eq!(
            cai,
            [
                "00-CITESTE.txt",
                "02-dezactiveaza-triggere.sql",
                "04-activeaza-triggere.sql",
                "06-licenta.sql",
                "08-ordine-triggere.sql",
                "09-obiecte-refacute/deploy.sql",
                "10-scripturi-client/01-01_update_Attribute.sql",
                "10-scripturi-client/02-02_Modele_de_contare.sql",
                "manifest.json",
            ]
        );
        assert_eq!(p.manifest.pasi[3].fel, FelPas::Manual);
        assert_eq!(p.manifest.pasi[11].fel, FelPas::Verificare);
    }

    #[test]
    fn fiecare_script_intra_in_productie_si_are_bom_si_crlf() {
        let a = analiza();
        let p = construieste(&intrare(&a, "PROD"));
        for f in p.fisiere.iter().filter(|f| {
            f.cale.ends_with(".sql")
                && !f.cale.starts_with(DIR_SCRIPTURI)
                && !f.cale.starts_with(DIR_REFACUTE)
        }) {
            assert!(f.octeti.starts_with(BOM), "{}", f.cale);
            let t = String::from_utf8_lossy(&f.octeti[3..]).to_string();
            assert!(t.contains("USE [PROD];\r\nGO"), "{}", f.cale);
            assert!(t.contains("IF DB_NAME() <> N'PROD'"), "{}", f.cale);
            assert!(
                t.trim_end().ends_with("SET NOEXEC OFF;\r\nGO"),
                "{}",
                f.cale
            );
            assert!(
                !t.replace("\r\n", "").contains('\n'),
                "{}: LF singur",
                f.cale
            );
        }
        let t = text(&p, "02-dezactiveaza-triggere.sql");
        assert!(t.contains("DISABLE TRIGGER ALL ON dbo.[Document];"));
        assert!(t.contains("DISABLE TRIGGER ALL ON dbo.[DocumentDetail];"));
        assert!(
            text(&p, "04-activeaza-triggere.sql").contains("ENABLE TRIGGER ALL ON dbo.[Document];")
        );
    }

    #[test]
    fn numele_bazei_cu_paranteza_si_apostrof_e_scapat() {
        let a = analiza();
        let p = construieste(&intrare(&a, "Prod]'%s"));
        let t = text(&p, "02-dezactiveaza-triggere.sql");
        assert!(t.contains("USE [Prod]]'%s];"), "{t}");
        assert!(t.contains("IF DB_NAME() <> N'Prod]''%s'"), "{t}");
        // numele e argument al lui RAISERROR, nu parte din mesaj
        assert!(t.contains("16, 1, N'Prod]''%s');"), "{t}");
        // o linie noua in nume nu iese din comentariu
        let p = construieste(&intrare(&a, "Prod\nDROP TABLE x"));
        let t = text(&p, "02-dezactiveaza-triggere.sql");
        assert!(
            t.contains("pachet de upgrade pentru Prod DROP TABLE x (MARTOR MARTOR_X"),
            "{t}"
        );
        assert!(t.lines().nth(1).unwrap().starts_with("-- generat"), "{t}");
    }

    #[test]
    fn ordinea_triggerelor_e_pazita_de_existenta() {
        let a = analiza();
        let p = construieste(&intrare(&a, "PROD"));
        let t = text(&p, "08-ordine-triggere.sql");
        assert_eq!(
            t.matches("EXEC sp_settriggerorder").count(),
            ORDINE_PRIMUL.len()
        );
        assert!(t.contains(
            "IF OBJECT_ID(N'dbo.trigger_DocumentSession_Insert', N'TR') IS NOT NULL\r\n    EXEC sp_settriggerorder @triggername = N'dbo.trigger_DocumentSession_Insert', @order = 'First', @stmttype = 'INSERT';"
        ), "{t}");
    }

    #[test]
    fn licenta_primeste_portul_implicit_sau_pe_cel_dat() {
        let a = analiza();
        let t = text(&construieste(&intrare(&a, "PROD")), "06-licenta.sql");
        assert!(t.contains("= N'CHARISMAERP:15151';"), "{t}");
        assert!(t.contains("sp_dropextendedproperty"));
        let mut i = intrare(&a, "PROD");
        i.licenta = Some("10.0.0.5:15000");
        assert!(text(&construieste(&i), "06-licenta.sql").contains("N'10.0.0.5:15000'"));
        // fara gazda: pasul lipseste si se spune
        i.licenta = None;
        let p = construieste(&i);
        assert!(!p.fisiere.iter().any(|f| f.cale == "06-licenta.sql"));
        assert!(!p.manifest.pasi.iter().any(|x| x.numar == 6));
        assert!(text(&p, "00-CITESTE.txt").contains("Pasul 6 (LicensingServer) lipseste"));
    }

    #[test]
    fn scripturile_clientului_se_copiaza_octet_cu_octet() {
        let a = analiza();
        let p = construieste(&intrare(&a, "PROD"));
        let f = p
            .fisiere
            .iter()
            .find(|f| f.cale == "10-scripturi-client/01-01_update_Attribute.sql")
            .unwrap();
        assert_eq!(f.octeti, vec![0xFF, 0xFE, b'x', 0]);
        assert_eq!(nume_sigur("../x\\y:z.sql"), "_x_y_z.sql");
        assert_eq!(nume_sigur("..."), "script.sql");
    }

    #[test]
    fn lista_spune_ce_e_refacut_si_ce_nu() {
        let a = analiza();
        let p = construieste(&intrare(&a, "PROD"));
        assert_eq!(p.manifest.nerefacute, vec!["dbo.pUitat".to_string()]);
        let t = text(&p, "00-CITESTE.txt");
        assert!(t.contains("Personalizari suprascrise de upgrade: 2"), "{t}");
        assert!(t.contains("NEREFACUTE"), "{t}");
        assert!(t.contains("    dbo.pUitat"), "{t}");
        assert!(t.contains("Refacute, in 09-obiecte-refacute (1)"), "{t}");
        assert!(t.contains("sterse de upgrade"), "{t}");
        assert!(t.contains("    dbo.pSters"), "{t}");
        assert!(
            t.contains("[ ]  3. (manual) CharismaDatabaseDeployer"),
            "{t}"
        );
        assert!(t.is_ascii());

        // pastrat pe versiunea noua: nu mai e nerefacut
        let mut i = intrare(&a, "PROD");
        i.pastrate_versiune_noua = vec!["dbo.puitat".into()];
        assert!(construieste(&i).manifest.nerefacute.is_empty());
    }

    #[test]
    fn fara_refacute_si_fara_scripturi_pasii_lipsesc() {
        let a = analiza();
        let mut i = intrare(&a, "PROD");
        i.fisiere_refacute.clear();
        i.refacute.clear();
        i.scripturi.clear();
        let p = construieste(&i);
        let numere: Vec<usize> = p.manifest.pasi.iter().map(|x| x.numar).collect();
        assert_eq!(numere, [0, 1, 2, 3, 4, 5, 6, 7, 8, 11]);
        assert_eq!(p.manifest.nerefacute.len(), 2);
        assert!(text(&p, "00-CITESTE.txt").contains("Pasul 9 (obiectele refacute) lipseste"));
    }

    #[test]
    fn verificarea_prinde_schimbat_lipsa_si_in_plus() {
        let a = analiza();
        let p = construieste(&intrare(&a, "PROD"));
        let mut gasite: BTreeMap<String, Vec<u8>> = p
            .fisiere
            .iter()
            .map(|f| (f.cale.clone(), f.octeti.clone()))
            .collect();
        assert!(verifica_pachet(&p.manifest, &gasite).is_empty());

        gasite.get_mut("08-ordine-triggere.sql").unwrap().push(b' ');
        gasite.remove("06-licenta.sql");
        gasite.insert("strecurat.sql".into(), b"DROP TABLE x".to_vec());
        let mut pr = verifica_pachet(&p.manifest, &gasite);
        pr.sort_by_key(|x| format!("{x:?}"));
        assert_eq!(
            pr,
            vec![
                ProblemaPachet::InPlus("strecurat.sql".into()),
                ProblemaPachet::Lipsa("06-licenta.sql".into()),
                ProblemaPachet::Schimbat("08-ordine-triggere.sql".into()),
            ]
        );
    }

    #[test]
    fn manifestul_se_citeste_inapoi() {
        let a = analiza();
        let p = construieste(&intrare(&a, "PROD"));
        let json = text(&p, MANIFEST);
        let m: Manifest = serde_json::from_str(&json).unwrap();
        assert_eq!(m, p.manifest);
        assert_eq!(m.pasi[0].fisiere[0].cale, "00-CITESTE.txt");
        assert_eq!(amprenta(b"abc").len(), 64);
    }
}
