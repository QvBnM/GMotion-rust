//! Ce ar face un script de deploy pe o baza: pentru fiecare obiect atins de
//! script, nou / identic / modificat / de sters, si comenzile care ar cadea.
//!
//! **Se strica astfel:** un obiect pe care scriptul il schimba iese
//! „identic" (si nu-l mai verifica nimeni inainte de rulare), sau o comanda
//! care ar cadea pe baza (`ALTER` pe ceva ce nu exista) nu e semnalata.
//!
//! **Un singur motor.** Modulele din script se compara cu baza prin acelasi
//! [`compara`] ca lista de obiecte: scriptul e martorul, baza e cea
//! modificata. Singura pregatire in plus e antetul adus la `CREATE <FEL>`
//! pe ambele parti (`gmotion_core::script::antet_create`), fiindca acelasi
//! corp trimis cu `ALTER` sau cu `CREATE OR ALTER` nu e o modificare.

use std::collections::BTreeMap;

use gmotion_core::script::{antet_create, instructiuni, Actiune, FelObiect, Instructiune};
use gmotion_db::Obiect;
use serde::{Deserialize, Serialize};

use crate::comparare::{compara, pregateste, Baza, Categorie};

/// Schema in care ajunge un nume scris fara schema. Pe serverele noastre
/// utilizatorii au `dbo` ca schema implicita; altfel obiectul ar ajunge in
/// alta parte decat crede analiza, si randul o spune.
pub const SCHEMA_IMPLICITA: &str = "dbo";

/// Ce s-ar intampla cu obiectul daca scriptul ruleaza pe baza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StareScript {
    /// Nu exista in baza; scriptul il creeaza.
    Nou,
    /// Exista si scriptul il schimba.
    Modificat,
    /// Exista; scriptul il sterge si nu-l mai creeaza.
    DeSters,
    /// Scriptul il sterge, dar baza nu-l are: nu se schimba nimic.
    StergereFaraEfect,
    /// Criptat in baza: nu se poate compara.
    Criptat,
    /// Tabel, sinonim, tip...: se stie doar daca exista, continutul nu se
    /// compara.
    Necomparat,
    /// Exista exact asa in baza: scriptul nu schimba nimic la el.
    Identic,
}

impl StareScript {
    pub fn eticheta(self) -> &'static str {
        match self {
            StareScript::Nou => "nou",
            StareScript::Modificat => "modificat",
            StareScript::DeSters => "de sters",
            StareScript::StergereFaraEfect => "stergere fara efect",
            StareScript::Criptat => "criptat",
            StareScript::Necomparat => "necomparat",
            StareScript::Identic => "identic",
        }
    }
}

/// Un obiect atins de script.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RandScript {
    /// `schema.nume`, cu majusculele din baza daca obiectul exista acolo.
    pub obiect: String,
    /// `PROCEDURE`, `FUNCTION`, `VIEW`, `TRIGGER`, `TABLE`, ...
    pub fel: String,
    /// Comenzile din script pe obiect, in ordine: `DROP`, `CREATE`.
    pub actiuni: Vec<String>,
    /// Linia ultimei comenzi (cea care decide efectul), de la 1.
    pub linie: usize,
    pub stare: StareScript,
    pub rezumat: String,
    /// Similaritatea, la `Modificat` cu text diferit.
    pub scor: Option<f64>,
    /// Cat la suta din obiect e atins, la `Modificat`.
    pub schimbat: Option<f64>,
    /// Comenzi care ar cadea pe baza asta, cu linia lor.
    pub avertizari: Vec<String>,
}

/// Rezultatul analizei. `script` si `baza_obiecte` sunt in forma pe care o
/// asteapta restul modulului (editorul, diferentele): martorul e scriptul.
#[derive(Debug, Clone)]
pub struct AnalizaScript {
    pub baza: String,
    pub randuri: Vec<RandScript>,
    /// Modulele create de script, cu textul lor original.
    pub script: Baza,
    /// Obiectele din baza care apar in script.
    pub baza_obiecte: Baza,
}

impl AnalizaScript {
    /// Cate randuri sunt in fiecare stare, in ordinea starilor.
    pub fn numaratoare(&self) -> Vec<(StareScript, usize)> {
        let mut n: BTreeMap<StareScript, usize> = BTreeMap::new();
        for r in &self.randuri {
            *n.entry(r.stare).or_default() += 1;
        }
        n.into_iter().collect()
    }
}

/// Familia de tipuri `sys.objects.type` a unui fel; primul e cel folosit
/// cand obiectul nu exista in baza.
fn tipuri(fel: &FelObiect) -> &'static [&'static str] {
    match fel {
        FelObiect::Procedura => &["P", "PC"],
        FelObiect::Functie => &["FN", "IF", "TF", "FS", "FT"],
        FelObiect::View => &["V"],
        FelObiect::Trigger => &["TR", "TA"],
        FelObiect::Tabel => &["U"],
        FelObiect::Altul(_) => &[],
    }
}

/// Obiectele scriptului, grupate pe `schema.nume` (fara majuscule: colatia
/// implicita a SQL Server), in ordinea primei aparitii.
fn grupeaza(instr: Vec<Instructiune>) -> Vec<(String, Vec<Instructiune>)> {
    let mut grupuri: Vec<(String, Vec<Instructiune>)> = Vec::new();
    for i in instr {
        let id = format!(
            "{}.{}",
            i.schema.as_deref().unwrap_or(SCHEMA_IMPLICITA),
            i.nume
        );
        match grupuri
            .iter_mut()
            .find(|(g, _)| g.eq_ignore_ascii_case(&id))
        {
            Some((_, v)) => v.push(i),
            None => grupuri.push((id, vec![i])),
        }
    }
    grupuri
}

/// Comenzile care ar cadea, urmarind daca obiectul exista dupa fiecare.
fn avertizari(instr: &[Instructiune], exista_in_baza: bool) -> Vec<String> {
    let mut exista = exista_in_baza;
    let mut rez = Vec::new();
    for i in instr {
        match i.actiune {
            Actiune::Creare => {
                if exista {
                    rez.push(format!(
                        "linia {}: CREATE pe un obiect care exista deja; comanda cade",
                        i.linie
                    ));
                }
                exista = true;
            }
            Actiune::Modificare => {
                if !exista {
                    rez.push(format!(
                        "linia {}: ALTER pe un obiect care nu exista; comanda cade",
                        i.linie
                    ));
                }
                exista = true;
            }
            Actiune::CreareSauModificare => exista = true,
            // un DROP fara obiect cade doar daca nu e pazit (`IF EXISTS`,
            // `if exists(select ...)`), iar garda nu se vede de aici
            Actiune::Stergere => exista = false,
        }
    }
    rez
}

/// Ce ar face `script` pe baza `baza`, ale carei obiecte sunt `obiecte`.
pub fn analizeaza_script(script: &str, baza: &str, obiecte: &[Obiect]) -> AnalizaScript {
    let grupuri = grupeaza(instructiuni(script));
    let in_baza = |id: &str| obiecte.iter().find(|o| o.id().eq_ignore_ascii_case(id));

    let mut randuri = Vec::with_capacity(grupuri.len());
    let mut de_comparat: Vec<(usize, Obiect, Obiect)> = Vec::new();
    let mut ale_scriptului: Vec<Obiect> = Vec::new();
    let mut ale_bazei: Vec<Obiect> = Vec::new();

    for (id, instr) in grupuri {
        let Some(ultima) = instr.last().cloned() else {
            continue;
        };
        let din_baza = in_baza(&id);
        let obiect = din_baza.map(Obiect::id).unwrap_or_else(|| id.clone());
        let mut rand = RandScript {
            obiect: obiect.clone(),
            fel: ultima.fel.cuvant(),
            actiuni: instr.iter().map(|i| i.actiune.cod().to_string()).collect(),
            linie: ultima.linie,
            stare: StareScript::Necomparat,
            rezumat: String::new(),
            scor: None,
            schimbat: None,
            avertizari: avertizari(&instr, din_baza.is_some()),
        };
        if instr.iter().any(|i| i.schema.is_none()) {
            rand.avertizari.push(format!(
                "numele e scris fara schema; analiza presupune {SCHEMA_IMPLICITA}"
            ));
        }
        if let Some(d) = din_baza {
            if !tipuri(&ultima.fel).is_empty()
                && !tipuri(&ultima.fel).contains(&d.tip.trim())
                && ultima.actiune != Actiune::Stergere
            {
                rand.avertizari.push(format!(
                    "in baza e {}, scriptul il trateaza ca {}",
                    gmotion_core::nume_tip(&d.tip),
                    ultima.fel.cuvant()
                ));
            }
        }
        match (ultima.actiune, ultima.fel.e_modul(), din_baza) {
            (Actiune::Stergere, _, Some(_)) => {
                rand.stare = StareScript::DeSters;
                rand.rezumat = "exista in baza; scriptul il sterge".into();
            }
            (Actiune::Stergere, _, None) => {
                rand.stare = StareScript::StergereFaraEfect;
                rand.rezumat = "nu exista in baza".into();
            }
            (_, true, _) => {
                let (schema, nume) = obiect
                    .split_once('.')
                    .unwrap_or((SCHEMA_IMPLICITA, &obiect));
                let tip = din_baza
                    .map(|d| d.tip.trim().to_string())
                    .filter(|t| tipuri(&ultima.fel).contains(&t.as_str()))
                    .unwrap_or_else(|| tipuri(&ultima.fel)[0].to_string());
                let s = Obiect {
                    schema: schema.to_string(),
                    nume: nume.to_string(),
                    tip,
                    definitie: ultima.text.clone().unwrap_or_default(),
                    setari: None,
                    modificat: None,
                    creat: None,
                };
                if let Some(d) = din_baza {
                    ale_bazei.push(d.clone());
                    de_comparat.push((randuri.len(), s.clone(), d.clone()));
                } else {
                    rand.stare = StareScript::Nou;
                    rand.rezumat = "nu exista in baza; scriptul il creeaza".into();
                }
                ale_scriptului.push(s);
            }
            (_, false, Some(_)) => {
                rand.rezumat = "exista in baza; structura nu se compara".into();
            }
            (_, false, None) if ultima.fel == FelObiect::Tabel => {
                rand.stare = StareScript::Nou;
                rand.rezumat = "nu exista in baza; scriptul il creeaza".into();
            }
            (_, false, None) => {
                rand.rezumat = "nu se verifica in baza".into();
            }
        }
        randuri.push(rand);
    }

    // Comparatia, printr-un singur `compara`, pe textele cu antetul adus la
    // `CREATE <FEL>`. Ce nu apare in rezultat e identic.
    let cu_antet = |o: &Obiect| Obiect {
        definitie: antet_create(&o.definitie),
        ..o.clone()
    };
    let s_cmp: Vec<Obiect> = de_comparat.iter().map(|(_, s, _)| cu_antet(s)).collect();
    let b_cmp: Vec<Obiect> = de_comparat.iter().map(|(_, _, b)| cu_antet(b)).collect();
    let comparare = compara(
        "script",
        &pregateste(&s_cmp),
        &[(baza.to_string(), pregateste(&b_cmp))],
        |_| {},
    );
    for (k, s, _) in &de_comparat {
        let rand = &mut randuri[*k];
        match comparare.randuri.iter().find(|r| r.obiect == s.id()) {
            None => {
                rand.stare = StareScript::Identic;
                rand.rezumat = "la fel ca in baza".into();
            }
            Some(r) if r.categorie == Categorie::Criptat => {
                rand.stare = StareScript::Criptat;
                rand.rezumat = r.rezumat.clone();
            }
            Some(r) => {
                rand.stare = StareScript::Modificat;
                rand.rezumat = r.rezumat.clone();
                rand.scor = r.scor;
                rand.schimbat = r.schimbat;
            }
        }
    }
    tracing::info!(
        target: "gmotion::modul",
        %baza,
        obiecte = randuri.len(),
        comparate = de_comparat.len(),
        "script analizat"
    );

    AnalizaScript {
        baza: baza.to_string(),
        randuri,
        script: pregateste(&ale_scriptului),
        baza_obiecte: pregateste(&ale_bazei),
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    fn ob(schema: &str, nume: &str, tip: &str, def: &str) -> Obiect {
        Obiect {
            schema: schema.into(),
            nume: nume.into(),
            tip: tip.into(),
            definitie: def.into(),
            setari: None,
            modificat: None,
            creat: None,
        }
    }

    fn stari(a: &AnalizaScript) -> Vec<(&str, StareScript)> {
        a.randuri
            .iter()
            .map(|r| (r.obiect.as_str(), r.stare))
            .collect()
    }

    #[test]
    fn drop_apoi_create_al_aceluiasi_corp_e_identic() {
        let script = "if exists(select * from sysobjects where id = object_id('p'))\n  drop procedure p\nGO\ncreate procedure p as\nselect 1\nGO\n";
        let baza = [ob(
            "dbo",
            "p",
            "P",
            "CREATE PROCEDURE [dbo].[p] AS\r\nSELECT 1",
        )];
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(stari(&a), vec![("dbo.p", StareScript::Identic)]);
        let r = &a.randuri[0];
        assert_eq!(r.actiuni, vec!["DROP", "CREATE"]);
        assert_eq!(r.linie, 4);
        // DROP inainte de CREATE: CREATE nu cade; numele fara schema, da
        assert_eq!(r.avertizari.len(), 1, "{:?}", r.avertizari);
        assert!(r.avertizari[0].contains("fara schema"));
    }

    #[test]
    fn alter_sau_create_or_alter_nu_e_modificare_daca_corpul_e_acelasi() {
        let baza = [
            ob("dbo", "p", "P", "CREATE PROC dbo.p AS SELECT 1"),
            ob("dbo", "v", "V", "CREATE VIEW dbo.v AS SELECT 1 AS a"),
        ];
        let script = "ALTER PROCEDURE dbo.p AS SELECT 1\nGO\nCREATE OR ALTER VIEW dbo.v AS SELECT 1 AS a\nGO";
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(
            stari(&a),
            vec![
                ("dbo.p", StareScript::Identic),
                ("dbo.v", StareScript::Identic)
            ]
        );
        assert!(a.randuri.iter().all(|r| r.avertizari.is_empty()));
    }

    #[test]
    fn corp_diferit_e_modificat_cu_rezumat_si_scor() {
        let baza = [ob(
            "dbo",
            "P",
            "P",
            "CREATE PROCEDURE dbo.P AS\nSELECT a FROM t\nSELECT b FROM u",
        )];
        let script = "CREATE OR ALTER PROCEDURE dbo.p AS\nSELECT a FROM t\nSELECT c FROM u\nGO";
        let a = analizeaza_script(script, "B", &baza);
        // majusculele din baza, nu din script
        assert_eq!(stari(&a), vec![("dbo.P", StareScript::Modificat)]);
        let r = &a.randuri[0];
        assert!(
            r.scor.is_some_and(|s| s > 50.0 && s < 100.0),
            "{:?}",
            r.scor
        );
        assert!(!r.rezumat.is_empty());
        // editorul are cu ce lucra: ambele parti, sub acelasi nume
        assert!(a.script.contains_key("dbo.P") && a.baza_obiecte.contains_key("dbo.P"));
    }

    #[test]
    fn nou_de_sters_si_stergere_fara_efect() {
        let baza = [ob("dbo", "vechi", "P", "CREATE PROC dbo.vechi AS SELECT 1")];
        let script = "CREATE PROCEDURE dbo.nou AS SELECT 1\nGO\nDROP PROCEDURE dbo.vechi\nGO\nDROP VIEW IF EXISTS dbo.lipsa\nGO";
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(
            stari(&a),
            vec![
                ("dbo.nou", StareScript::Nou),
                ("dbo.vechi", StareScript::DeSters),
                ("dbo.lipsa", StareScript::StergereFaraEfect),
            ]
        );
        assert_eq!(
            a.numaratoare(),
            vec![
                (StareScript::Nou, 1),
                (StareScript::DeSters, 1),
                (StareScript::StergereFaraEfect, 1)
            ]
        );
    }

    #[test]
    fn comenzile_care_ar_cadea_sunt_semnalate() {
        let baza = [ob(
            "dbo",
            "exista",
            "P",
            "CREATE PROC dbo.exista AS SELECT 1",
        )];
        let script =
            "CREATE PROCEDURE dbo.exista AS SELECT 1\nGO\nALTER PROCEDURE dbo.lipsa AS SELECT 1\nGO";
        let a = analizeaza_script(script, "B", &baza);
        assert!(a.randuri[0].avertizari[0].contains("linia 1: CREATE"));
        assert!(a.randuri[1].avertizari[0].contains("linia 3: ALTER"));
        assert_eq!(a.randuri[1].stare, StareScript::Nou);
    }

    #[test]
    fn tabelele_si_altele_nu_se_compara() {
        let baza = [ob(
            "dbo",
            "T",
            "U",
            "CREATE TABLE [dbo].[T] (\n  a int NULL\n)",
        )];
        let script = "ALTER TABLE dbo.T ADD b int\nCREATE TABLE dbo.Noua (x int)\nGO\nCREATE SYNONYM dbo.s FOR x.y";
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(
            stari(&a),
            vec![
                ("dbo.T", StareScript::Necomparat),
                ("dbo.Noua", StareScript::Nou),
                ("dbo.s", StareScript::Necomparat),
            ]
        );
    }

    #[test]
    fn obiect_criptat_si_tip_schimbat() {
        let baza = [
            ob("dbo", "c", "P", ""),
            ob("dbo", "x", "V", "CREATE VIEW dbo.x AS SELECT 1 AS a"),
        ];
        let script = "ALTER PROC dbo.c AS SELECT 1\nGO\nCREATE OR ALTER PROC dbo.x AS SELECT 1\nGO";
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(a.randuri[0].stare, StareScript::Criptat);
        assert_eq!(a.randuri[1].stare, StareScript::Modificat);
        assert!(a.randuri[1].avertizari[0].contains("in baza e view"));
    }

    #[test]
    fn etichetele_starilor() {
        assert_eq!(StareScript::DeSters.eticheta(), "de sters");
        assert_eq!(
            StareScript::StergereFaraEfect.eticheta(),
            "stergere fara efect"
        );
        assert_eq!(StareScript::Identic.eticheta(), "identic");
    }
}
