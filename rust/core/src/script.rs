//! Ce obiecte atinge un script de deploy: din textul lui (batch-uri cu `GO`),
//! instructiunile care creeaza, modifica sau sterg obiecte, cu schema, nume,
//! linia si, pentru module, textul batch-ului.
//!
//! **Se strica astfel:** un obiect atins de script lipseste din lista (si nu-l
//! mai verifica nimeni inainte de rulare), sau apare unul pe care scriptul nu-l
//! atinge: un `CREATE` dintr-un comentariu, dintr-un string, ori un
//! `CREATE TABLE #t` din corpul unei proceduri luat drept tabel creat.
//!
//! Nu e un parser T-SQL. Se uita doar la cod (granitele vin din `lexer`) si
//! recunoaste cateva forme: `CREATE [OR ALTER] | ALTER <fel> nume` si
//! `DROP <fel> [IF EXISTS] nume[, nume]`. Un modul (procedura, functie, view,
//! trigger) e singur in batch-ul lui, deci dupa antetul lui restul batch-ului
//! e corp si nu se mai cauta nimic in el. SQL-ul dinamic (`EXEC('CREATE ...')`)
//! nu se vede: e string.

use crate::lexer::{linii_go, segmente, Fel};

/// Ce face o instructiune cu obiectul.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actiune {
    /// `CREATE`: cade daca obiectul exista deja.
    Creare,
    /// `ALTER`: cade daca obiectul nu exista.
    Modificare,
    /// `CREATE OR ALTER`: merge in ambele cazuri.
    CreareSauModificare,
    /// `DROP`.
    Stergere,
}

impl Actiune {
    /// Cuvintele din script, pentru afisare.
    pub fn cod(self) -> &'static str {
        match self {
            Actiune::Creare => "CREATE",
            Actiune::Modificare => "ALTER",
            Actiune::CreareSauModificare => "CREATE OR ALTER",
            Actiune::Stergere => "DROP",
        }
    }
}

/// Ce fel de obiect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FelObiect {
    Procedura,
    Functie,
    View,
    Trigger,
    Tabel,
    /// `SYNONYM`, `TYPE`, `SEQUENCE`, `SCHEMA`: cuvantul, cu litere mici.
    Altul(String),
}

impl FelObiect {
    /// Modul: are text in `sys.sql_modules`, deci se poate compara cu baza.
    pub fn e_modul(&self) -> bool {
        matches!(
            self,
            FelObiect::Procedura | FelObiect::Functie | FelObiect::View | FelObiect::Trigger
        )
    }

    /// Cuvantul T-SQL, cu majuscule.
    pub fn cuvant(&self) -> String {
        match self {
            FelObiect::Procedura => "PROCEDURE".into(),
            FelObiect::Functie => "FUNCTION".into(),
            FelObiect::View => "VIEW".into(),
            FelObiect::Trigger => "TRIGGER".into(),
            FelObiect::Tabel => "TABLE".into(),
            FelObiect::Altul(c) => c.to_ascii_uppercase(),
        }
    }

    fn din_cuvant(c: &str) -> Option<FelObiect> {
        Some(match c.to_ascii_lowercase().as_str() {
            "proc" | "procedure" => FelObiect::Procedura,
            "function" => FelObiect::Functie,
            "view" => FelObiect::View,
            "trigger" => FelObiect::Trigger,
            "table" => FelObiect::Tabel,
            c @ ("synonym" | "type" | "sequence" | "schema") => FelObiect::Altul(c.to_string()),
            _ => return None,
        })
    }
}

/// O instructiune din script care atinge un obiect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instructiune {
    pub actiune: Actiune,
    pub fel: FelObiect,
    /// `None` cand numele n-are schema (`DROP PROCEDURE p`): obiectul e in
    /// schema implicita a celui care ruleaza scriptul.
    pub schema: Option<String>,
    pub nume: String,
    /// Linia cuvantului `CREATE` / `ALTER` / `DROP`, de la 1, in tot scriptul.
    pub linie: usize,
    /// Batch-ul care creeaza modulul, fara spatiile de la capete. Doar la
    /// module create sau modificate: asta ajunge in `sys.sql_modules`.
    pub text: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FelJeton {
    Cuvant,
    Identificator,
    Semn,
}

#[derive(Debug, Clone)]
struct Jeton {
    fel: FelJeton,
    /// Pentru identificatori: interiorul, fara paranteze si fara dublari.
    text: String,
    start: usize,
    sfarsit: usize,
}

fn e_caracter_cuvant(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '@' | '#' | '$')
}

/// Jetoanele de cod ale unui text: cuvinte, identificatori delimitati si
/// semne. Comentariile si string-urile nu dau jetoane.
fn jetoane(text: &str) -> Vec<Jeton> {
    let mut rez = Vec::new();
    for s in segmente(text) {
        let bucata = &text[s.start..s.sfarsit];
        match s.fel {
            Fel::Cod => {
                let mut it = bucata.char_indices().peekable();
                while let Some((i, c)) = it.next() {
                    if c.is_whitespace() {
                        continue;
                    }
                    let start = s.start + i;
                    if e_caracter_cuvant(c) {
                        let mut sf = start + c.len_utf8();
                        while let Some(&(j, d)) = it.peek() {
                            if !e_caracter_cuvant(d) {
                                break;
                            }
                            sf = s.start + j + d.len_utf8();
                            it.next();
                        }
                        rez.push(Jeton {
                            fel: FelJeton::Cuvant,
                            text: text[start..sf].to_string(),
                            start,
                            sfarsit: sf,
                        });
                    } else {
                        rez.push(Jeton {
                            fel: FelJeton::Semn,
                            text: c.to_string(),
                            start,
                            sfarsit: start + c.len_utf8(),
                        });
                    }
                }
            }
            Fel::IdentificatorParanteze | Fel::IdentificatorGhilimele => {
                let (deschis, inchis) = if s.fel == Fel::IdentificatorParanteze {
                    ("[", "]")
                } else {
                    ("\"", "\"")
                };
                let fara = bucata.strip_prefix(deschis).unwrap_or(bucata);
                let interior = fara.strip_suffix(inchis).unwrap_or(fara);
                rez.push(Jeton {
                    fel: FelJeton::Identificator,
                    text: interior.replace(&format!("{inchis}{inchis}"), inchis),
                    start: s.start,
                    sfarsit: s.sfarsit,
                });
            }
            // un string intrerupe un nume (`object_id('x')`), deci e semn
            Fel::Sir => rez.push(Jeton {
                fel: FelJeton::Semn,
                text: "'".into(),
                start: s.start,
                sfarsit: s.sfarsit,
            }),
            Fel::ComentariuLinie | Fel::ComentariuBloc => {}
        }
    }
    rez
}

fn e_cuvant(j: Option<&Jeton>, c: &str) -> bool {
    j.is_some_and(|j| j.fel == FelJeton::Cuvant && j.text.eq_ignore_ascii_case(c))
}

fn e_semn(j: Option<&Jeton>, c: &str) -> bool {
    j.is_some_and(|j| j.fel == FelJeton::Semn && j.text == c)
}

/// Un nume din mai multe parti incepand cu `j[i]`: partile si pozitia de dupa
/// el. `db..x` da o parte goala in mijloc.
fn citeste_nume(j: &[Jeton], mut i: usize) -> Option<(Vec<String>, usize)> {
    let parte = |t: Option<&Jeton>| {
        t.filter(|t| t.fel != FelJeton::Semn)
            .map(|t| t.text.clone())
    };
    let mut parti = vec![parte(j.get(i))?];
    i += 1;
    while e_semn(j.get(i), ".") {
        i += 1;
        match parte(j.get(i)) {
            Some(p) => {
                parti.push(p);
                i += 1;
            }
            None => parti.push(String::new()),
        }
    }
    if parti.last().is_some_and(String::is_empty) {
        return None;
    }
    Some((parti, i))
}

fn schema_si_nume(parti: &[String]) -> (Option<String>, String) {
    match parti {
        [nume] => (None, nume.clone()),
        [.., schema, nume] if schema.is_empty() => (None, nume.clone()),
        [.., schema, nume] => (Some(schema.clone()), nume.clone()),
        [] => (None, String::new()),
    }
}

/// Linia (de la 1) a pozitiei `poz`.
fn linia(text: &str, poz: usize) -> usize {
    text.as_bytes()[..poz]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

/// Antetul unui modul in jetoane: `(actiune, fel, indicele de dupa cuvantul
/// felului)`, daca `j[i]` incepe `CREATE [OR ALTER] <fel>` sau `ALTER <fel>`.
fn antet(j: &[Jeton], i: usize) -> Option<(Actiune, FelObiect, usize)> {
    let (actiune, poz_fel) = if e_cuvant(j.get(i), "create") {
        if e_cuvant(j.get(i + 1), "or") && e_cuvant(j.get(i + 2), "alter") {
            (Actiune::CreareSauModificare, i + 3)
        } else {
            (Actiune::Creare, i + 1)
        }
    } else if e_cuvant(j.get(i), "alter") {
        (Actiune::Modificare, i + 1)
    } else {
        return None;
    };
    let t = j.get(poz_fel).filter(|t| t.fel == FelJeton::Cuvant)?;
    let fel = FelObiect::din_cuvant(&t.text)?;
    Some((actiune, fel, poz_fel + 1))
}

/// Instructiunile batch-ului `script[start..sfarsit]`.
fn din_batch(script: &str, start: usize, sfarsit: usize, rez: &mut Vec<Instructiune>) {
    let batch = &script[start..sfarsit];
    let j = jetoane(batch);
    let mut i = 0usize;
    while i < j.len() {
        if e_cuvant(j.get(i), "drop") {
            let Some(fel) = j
                .get(i + 1)
                .filter(|t| t.fel == FelJeton::Cuvant)
                .and_then(|t| FelObiect::din_cuvant(&t.text))
            else {
                i += 1;
                continue;
            };
            let linie = linia(script, start + j[i].start);
            let mut k = i + 2;
            if e_cuvant(j.get(k), "if") && e_cuvant(j.get(k + 1), "exists") {
                k += 2;
            }
            while let Some((parti, dupa)) = citeste_nume(&j, k) {
                let (schema, nume) = schema_si_nume(&parti);
                if !nume.starts_with('#') {
                    rez.push(Instructiune {
                        actiune: Actiune::Stergere,
                        fel: fel.clone(),
                        schema,
                        nume,
                        linie,
                        text: None,
                    });
                }
                k = dupa;
                if !e_semn(j.get(k), ",") {
                    break;
                }
                k += 1;
            }
            i = k.max(i + 1);
            continue;
        }
        let Some((actiune, fel, dupa_fel)) = antet(&j, i) else {
            i += 1;
            continue;
        };
        let Some((parti, dupa)) = citeste_nume(&j, dupa_fel) else {
            i = dupa_fel;
            continue;
        };
        let (schema, nume) = schema_si_nume(&parti);
        let linie = linia(script, start + j[i].start);
        if fel.e_modul() {
            rez.push(Instructiune {
                actiune,
                fel,
                schema,
                nume,
                linie,
                text: Some(batch.trim().to_string()),
            });
            // restul batch-ului e corpul modulului
            return;
        }
        if !nume.starts_with('#') && !nume.starts_with('@') {
            rez.push(Instructiune {
                actiune,
                fel,
                schema,
                nume,
                linie,
                text: None,
            });
        }
        i = dupa;
    }
}

/// Instructiunile scriptului care creeaza, modifica sau sterg obiecte, in
/// ordinea din script. Batch-urile se taie pe liniile `GO`, ca in `sqlcmd`.
pub fn instructiuni(script: &str) -> Vec<Instructiune> {
    let go: std::collections::BTreeSet<usize> = linii_go(script).into_iter().collect();
    let mut rez = Vec::new();
    let mut start = 0usize;
    let mut poz = 0usize;
    for (nr, linie) in script.split('\n').enumerate() {
        let sf = poz + linie.len();
        if go.contains(&(nr + 1)) {
            din_batch(script, start, poz, &mut rez);
            start = (sf + 1).min(script.len());
        }
        poz = (sf + 1).min(script.len());
    }
    if start < script.len() {
        din_batch(script, start, script.len(), &mut rez);
    }
    rez
}

/// Antetul modulului adus la `CREATE <FEL>`: `ALTER`, `CREATE OR ALTER`,
/// `create proc` dau acelasi text. Se foloseste doar ca doua versiuni ale
/// aceluiasi modul sa nu iasa „modificate" din cauza cuvantului cu care au
/// fost trimise la server; textul afisat si cel deployat raman cele originale.
/// Fara antet de modul, textul ramane neatins.
pub fn antet_create(text: &str) -> String {
    let j = jetoane(text);
    for i in 0..j.len() {
        if let Some((_, fel, dupa_fel)) = antet(&j, i) {
            if !fel.e_modul() {
                continue;
            }
            let (s, f) = (j[i].start, j[dupa_fel - 1].sfarsit);
            return format!("{}CREATE {}{}", &text[..s], fel.cuvant(), &text[f..]);
        }
    }
    text.to_string()
}

#[cfg(test)]
mod teste {
    use super::*;

    fn scurt(text: &str) -> Vec<(Actiune, FelObiect, Option<String>, String, usize)> {
        instructiuni(text)
            .into_iter()
            .map(|i| (i.actiune, i.fel, i.schema, i.nume, i.linie))
            .collect()
    }

    #[test]
    fn if_exists_drop_apoi_create_in_batch_urile_lor() {
        let s = "if exists( select * from sysobjects where id = object_id('uspX')  )\r\n  drop procedure uspX\r\nGO\r\ncreate procedure uspX\r\n @a int\r\nas\r\nbegin\r\n CREATE TABLE #t(a int)\r\n drop table #t\r\nend\r\nGO\r\n";
        let r = instructiuni(s);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].actiune, Actiune::Stergere);
        assert_eq!(r[0].fel, FelObiect::Procedura);
        assert_eq!((r[0].schema.as_deref(), r[0].nume.as_str()), (None, "uspX"));
        assert_eq!(r[0].linie, 2);
        assert_eq!(r[1].actiune, Actiune::Creare);
        assert_eq!(r[1].linie, 4);
        let text = r[1].text.as_deref().unwrap();
        assert!(text.starts_with("create procedure uspX"));
        assert!(text.ends_with("end"));
    }

    #[test]
    fn create_din_comentarii_si_stringuri_nu_conteaza() {
        let s = "-- CREATE PROCEDURE dbo.Fals\n/* ALTER VIEW dbo.Fals2 */\nPRINT 'CREATE TABLE dbo.Fals3'\nGO\nALTER VIEW [dbo].[V1] AS SELECT 1 AS a\nGO\n";
        assert_eq!(
            scurt(s),
            vec![(
                Actiune::Modificare,
                FelObiect::View,
                Some("dbo".into()),
                "V1".into(),
                5
            )]
        );
    }

    #[test]
    fn create_or_alter_si_numele_cu_paranteze_si_ghilimele() {
        let s = "CREATE OR ALTER PROC [sales].[p]]x] AS SELECT 1\ngo\ncreate function \"f\" () returns int as begin return 1 end";
        let r = scurt(s);
        assert_eq!(r[0].0, Actiune::CreareSauModificare);
        assert_eq!(r[0].1, FelObiect::Procedura);
        assert_eq!((r[0].2.as_deref(), r[0].3.as_str()), (Some("sales"), "p]x"));
        assert_eq!(r[1].1, FelObiect::Functie);
        assert_eq!((r[1].2.as_deref(), r[1].3.as_str()), (None, "f"));
    }

    #[test]
    fn drop_cu_if_exists_si_lista_de_nume() {
        let s = "DROP PROCEDURE IF EXISTS dbo.a, b, [x].[c];\nDROP TABLE #tmp\nDROP INDEX ix ON dbo.t\nALTER TABLE dbo.t DROP COLUMN c";
        let r = scurt(s);
        let nume: Vec<_> = r.iter().map(|x| (x.2.clone(), x.3.clone())).collect();
        assert_eq!(
            nume,
            vec![
                (Some("dbo".into()), "a".into()),
                (None, "b".into()),
                (Some("x".into()), "c".into()),
                (Some("dbo".into()), "t".into()),
            ]
        );
        assert!(r[..3].iter().all(|x| x.0 == Actiune::Stergere));
        assert_eq!(
            (r[3].0, r[3].1.clone()),
            (Actiune::Modificare, FelObiect::Tabel)
        );
    }

    #[test]
    fn tabelele_temporare_si_variabilele_nu_sunt_obiecte() {
        let s = "CREATE TABLE #a (x int)\nCREATE TABLE dbo.Real (x int)\nCREATE TABLE ##g (x int)";
        let r = scurt(s);
        assert_eq!(r.len(), 1);
        assert_eq!(
            (r[0].1.clone(), r[0].3.as_str()),
            (FelObiect::Tabel, "Real")
        );
    }

    #[test]
    fn fara_go_final_si_cu_numele_pe_trei_parti() {
        let s =
            "SET ANSI_NULLS ON\nGO\nCREATE TRIGGER Baza.dbo.tr ON dbo.t AFTER INSERT AS SELECT 1";
        let r = scurt(s);
        assert_eq!(r.len(), 1);
        assert_eq!(
            (r[0].1.clone(), r[0].2.as_deref(), r[0].3.as_str(), r[0].4),
            (FelObiect::Trigger, Some("dbo"), "tr", 3)
        );
    }

    #[test]
    fn altele_sinonim_tip_schema() {
        let s = "CREATE SYNONYM dbo.s FOR x.y\nGO\nDROP TYPE dbo.TipT\nGO\nCREATE SCHEMA rap";
        let r = scurt(s);
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].1, FelObiect::Altul("synonym".into()));
        assert_eq!(
            (r[1].0, r[1].1.clone()),
            (Actiune::Stergere, FelObiect::Altul("type".into()))
        );
        assert_eq!((r[2].2.clone(), r[2].3.as_str()), (None, "rap"));
    }

    #[test]
    fn scriptul_fara_obiecte_da_lista_goala() {
        assert!(instructiuni("").is_empty());
        assert!(instructiuni("SELECT 1\nGO\nUPDATE t SET a = 1\n").is_empty());
    }

    #[test]
    fn antetul_se_aduce_la_create() {
        assert_eq!(
            antet_create("/* x */ alter proc dbo.p as select 1"),
            "/* x */ CREATE PROCEDURE dbo.p as select 1"
        );
        assert_eq!(
            antet_create("CREATE OR ALTER VIEW v AS SELECT 1"),
            "CREATE VIEW v AS SELECT 1"
        );
        assert_eq!(
            antet_create("-- ALTER PROC x\nCREATE FUNCTION f() RETURNS INT AS BEGIN RETURN 1 END"),
            "-- ALTER PROC x\nCREATE FUNCTION f() RETURNS INT AS BEGIN RETURN 1 END"
        );
        assert_eq!(antet_create("SELECT 1"), "SELECT 1");
        assert_eq!(
            antet_create("ALTER TABLE t ADD c int"),
            "ALTER TABLE t ADD c int"
        );
    }

    #[test]
    fn actiunea_si_felul_au_cuvintele_lor() {
        assert_eq!(Actiune::CreareSauModificare.cod(), "CREATE OR ALTER");
        assert_eq!(Actiune::Stergere.cod(), "DROP");
        assert_eq!(FelObiect::Procedura.cuvant(), "PROCEDURE");
        assert_eq!(FelObiect::Altul("synonym".into()).cuvant(), "SYNONYM");
        assert!(FelObiect::Trigger.e_modul());
        assert!(!FelObiect::Tabel.e_modul());
    }
}
