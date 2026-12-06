//! Verificarile din ghidul de upgrade CORE: colatia, triggerele de pe
//! `Document` / `DocumentDetail`, ordinea triggerelor, licenta, porturile.
//!
//! **Se strica astfel:** o verificare spune „ok" pe o baza care nu e buna
//! (pas uitat ajuns in productie), sau cade pe una buna (zgomot care face ca
//! raportul sa fie ignorat). Fiecare verificare are un cod stabil si un motiv,
//! ca din raport sa se vada ce s-a decis si pe ce.

use gmotion_db::StareUpgrade;
use serde::{Deserialize, Serialize};

/// Colatia ceruta de ghid, si pe server, si pe baza.
pub const COLATIE: &str = "SQL_Latin1_General_CP1_CS_AS";

/// Portul License Server-ului CharismaERP.
pub const PORT_LICENTA: u16 = 15151;

/// Porturile din ghid („Reguli porturi"): SQL Server, serverul de aplicatie,
/// License Server. SQL Browser (1434) e UDP: nu se verifica aici.
pub const PORTURI: [(u16, &str); 9] = [
    (1433, "SQL Server"),
    (9085, "Application Server"),
    (8001, "Application Server"),
    (8002, "Application Server"),
    (8003, "Application Server"),
    (8086, "Application Server"),
    (8011, "Application Server"),
    (29085, "Application Server"),
    (PORT_LICENTA, "License Server"),
];

/// Tabelele pe care ghidul dezactiveaza triggerele inainte de deployer si le
/// reactiveaza dupa.
pub const TABELE_TRIGGERE: [&str; 2] = ["Document", "DocumentDetail"];

/// Triggerele care trebuie sa fie primele pe eveniment, din
/// `11_trigger_order.sql` (scripturile de upgrade, 2026-12-06), fara
/// repetitiile din script.
pub const ORDINE_PRIMUL: [(&str, &str); 20] = [
    (
        "trgPartInvoicePayment_PartInvoicePaymentSession_Ins",
        "INSERT",
    ),
    (
        "trgPartInvoicePayment_PartInvoicePaymentSession_Upd",
        "UPDATE",
    ),
    (
        "trgPartInvoicePayment_PartInvoicePaymentSession_Del",
        "DELETE",
    ),
    ("trigger_BusinessTransactionSession_Insert", "INSERT"),
    ("trigger_BusinessTransactionSession_Delete", "DELETE"),
    (
        "trigger_BusinessTranXSourceDocumentSession_Insert",
        "INSERT",
    ),
    (
        "trigger_BusinessTranXSourceDocumentSession_Delete",
        "DELETE",
    ),
    ("trigger_DocumentSession_Insert", "INSERT"),
    ("trigger_DocumentSession_Update", "UPDATE"),
    ("trigger_DocumentSession_Delete", "DELETE"),
    ("trigger_DocumentDetailSession_Insert", "INSERT"),
    ("trigger_DocumentDetailSession_Update", "UPDATE"),
    ("trigger_DocumentDetailSession_Delete", "DELETE"),
    ("trg_PriceListDetail_ValidTo", "INSERT"),
    ("PartInvoicePaymentInvoiceEventsTrg", "INSERT"),
    ("PartInvoicePaymentInvoiceEventsTrg", "UPDATE"),
    ("PartInvoicePaymentInvoiceEventsTrg", "DELETE"),
    ("PartInvoicePaymentPaymentEventsTrg", "INSERT"),
    ("PartInvoicePaymentPaymentEventsTrg", "UPDATE"),
    ("PartInvoicePaymentPaymentEventsTrg", "DELETE"),
];

/// Cat de grav.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    Ok,
    /// De privit, dar nu neaparat gresit (un trigger lipsa in versiunea asta,
    /// un port care conteaza doar pe serverul de aplicatie).
    Avertizare,
    /// Gresit: de reparat inainte de productie.
    Eroare,
}

impl Nivel {
    pub fn eticheta(self) -> &'static str {
        match self {
            Nivel::Ok => "ok",
            Nivel::Avertizare => "atentie",
            Nivel::Eroare => "EROARE",
        }
    }
}

/// O verificare: cod stabil (`colatie_server`, `port_1433`...), titlu,
/// nivel si de ce.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verificare {
    pub cod: String,
    pub titlu: String,
    pub nivel: Nivel,
    pub detaliu: String,
}

fn v(cod: &str, titlu: &str, nivel: Nivel, detaliu: impl Into<String>) -> Verificare {
    Verificare {
        cod: cod.to_string(),
        titlu: titlu.to_string(),
        nivel,
        detaliu: detaliu.into(),
    }
}

/// Primele `n` elemente, despartite prin virgula, plus cate au ramas: un
/// rand de raport nu trebuie sa devina un paragraf.
fn scurt(lista: &[String], n: usize) -> String {
    if lista.len() <= n {
        lista.join(", ")
    } else {
        format!("{} si inca {}", lista[..n].join(", "), lista.len() - n)
    }
}

fn colatie(cod: &str, titlu: &str, gasita: &str) -> Verificare {
    if gasita.eq_ignore_ascii_case(COLATIE) {
        v(cod, titlu, Nivel::Ok, gasita)
    } else if gasita.is_empty() {
        v(
            cod,
            titlu,
            Nivel::Eroare,
            format!("necunoscuta; ceruta {COLATIE}"),
        )
    } else {
        v(
            cod,
            titlu,
            Nivel::Eroare,
            format!("{gasita}; ceruta {COLATIE}"),
        )
    }
}

/// Verificarile pe starea unei baze, in ordinea din raport.
pub fn verifica(stare: &StareUpgrade) -> Vec<Verificare> {
    let mut out = vec![
        colatie(
            "colatie_server",
            "Colatia serverului",
            &stare.colatie_server,
        ),
        colatie("colatie_baza", "Colatia bazei", &stare.colatie_baza),
    ];

    // triggerele de pe Document / DocumentDetail, reactivate dupa deployer
    let pe_tabele: Vec<_> = stare
        .triggere
        .iter()
        .filter(|t| {
            t.schema.eq_ignore_ascii_case("dbo")
                && TABELE_TRIGGERE
                    .iter()
                    .any(|x| t.tabel.eq_ignore_ascii_case(x))
        })
        .collect();
    let dezactivate: Vec<String> = pe_tabele
        .iter()
        .filter(|t| !t.activ)
        .map(|t| format!("{}.{}", t.tabel, t.nume))
        .collect();
    out.push(if pe_tabele.is_empty() {
        v(
            "triggere_document",
            "Triggere active pe Document / DocumentDetail",
            Nivel::Avertizare,
            "niciun trigger pe dbo.Document / dbo.DocumentDetail: e o baza CharismaERP?",
        )
    } else if dezactivate.is_empty() {
        v(
            "triggere_document",
            "Triggere active pe Document / DocumentDetail",
            Nivel::Ok,
            format!("{} triggere, toate active", pe_tabele.len()),
        )
    } else {
        v(
            "triggere_document",
            "Triggere active pe Document / DocumentDetail",
            Nivel::Eroare,
            format!(
                "dezactivate: {} (ENABLE TRIGGER ALL dupa deployer)",
                scurt(&dezactivate, 5)
            ),
        )
    });

    // ordinea din 11_trigger_order.sql
    let mut lipsa = Vec::new();
    let mut gresite = Vec::new();
    for (nume, fel) in ORDINE_PRIMUL {
        // toate triggerele cu numele asta (pe tabele diferite pot exista
        // doua cu acelasi nume in scheme diferite)
        let cu_nume: Vec<_> = stare
            .triggere
            .iter()
            .filter(|t| t.nume.eq_ignore_ascii_case(nume))
            .collect();
        if cu_nume.is_empty() {
            lipsa.push(format!("{nume} ({fel})"));
        } else if !cu_nume.iter().any(|t| {
            t.evenimente
                .iter()
                .any(|e| e.fel.eq_ignore_ascii_case(fel) && e.primul)
        }) {
            gresite.push(format!("{nume} ({fel})"));
        }
    }
    let total = ORDINE_PRIMUL.len();
    out.push(if !gresite.is_empty() {
        v(
            "ordine_triggere",
            "Ordinea triggerelor (11_trigger_order)",
            Nivel::Eroare,
            format!(
                "nu sunt First: {} (ruleaza 11_trigger_order.sql){}",
                scurt(&gresite, 5),
                if lipsa.is_empty() {
                    String::new()
                } else {
                    format!("; lipsesc: {}", scurt(&lipsa, 5))
                }
            ),
        )
    } else if lipsa.len() == total {
        v(
            "ordine_triggere",
            "Ordinea triggerelor (11_trigger_order)",
            Nivel::Avertizare,
            "niciunul din triggerele din 11_trigger_order nu exista pe baza",
        )
    } else if !lipsa.is_empty() {
        v(
            "ordine_triggere",
            "Ordinea triggerelor (11_trigger_order)",
            Nivel::Avertizare,
            format!(
                "{} din {total} sunt First; lipsesc: {}",
                total - lipsa.len(),
                scurt(&lipsa, 5)
            ),
        )
    } else {
        v(
            "ordine_triggere",
            "Ordinea triggerelor (11_trigger_order)",
            Nivel::Ok,
            format!("toate {total} sunt First"),
        )
    });

    out.push(licenta(stare.licensing_server.as_deref()));
    out
}

/// `LicensingServer` trebuie sa fie `host:15151`.
fn licenta(valoare: Option<&str>) -> Verificare {
    const COD: &str = "licensing_server";
    const TITLU: &str = "LicensingServer pe baza";
    let Some(val) = valoare.map(str::trim).filter(|x| !x.is_empty()) else {
        return v(
            COD,
            TITLU,
            Nivel::Eroare,
            "lipseste: ruleaza scriptul pentru baza licentiata",
        );
    };
    match val.rsplit_once(':') {
        Some((gazda, port)) if !gazda.trim().is_empty() => match port.trim().parse::<u16>() {
            Ok(PORT_LICENTA) => v(COD, TITLU, Nivel::Ok, val),
            Ok(alt) => v(
                COD,
                TITLU,
                Nivel::Avertizare,
                format!("{val}: portul {alt}, nu {PORT_LICENTA}; trebuie sa fie cel din configurarea License Server"),
            ),
            Err(_) => v(
                COD,
                TITLU,
                Nivel::Eroare,
                format!("{val}: portul nu e un numar"),
            ),
        },
        _ => v(
            COD,
            TITLU,
            Nivel::Eroare,
            format!("{val}: nu are forma host:{PORT_LICENTA}"),
        ),
    }
}

/// Rezultatele porturilor (din `gmotion_platforma::retea::port_deschis`), ca
/// verificari. Un port inchis e avertizare: serverul de aplicatie si License
/// Server-ul pot sta pe alta masina decat cea data.
pub fn porturi(gazda: &str, rezultate: &[(u16, bool)]) -> Vec<Verificare> {
    rezultate
        .iter()
        .map(|&(port, deschis)| {
            let rol = PORTURI
                .iter()
                .find(|(p, _)| *p == port)
                .map(|(_, r)| *r)
                .unwrap_or("port");
            let titlu = format!("Port {port} ({rol})");
            if deschis {
                v(
                    &format!("port_{port}"),
                    &titlu,
                    Nivel::Ok,
                    format!("{gazda}:{port} raspunde"),
                )
            } else {
                v(
                    &format!("port_{port}"),
                    &titlu,
                    Nivel::Avertizare,
                    format!(
                        "{gazda}:{port} nu raspunde (firewall, serviciu oprit sau alta masina)"
                    ),
                )
            }
        })
        .collect()
}

#[cfg(test)]
mod teste {
    use super::*;
    use gmotion_db::{EvenimentTrigger, TriggerDml};

    fn trigger(tabel: &str, nume: &str, activ: bool, primul: &[&str]) -> TriggerDml {
        TriggerDml {
            schema: "dbo".into(),
            tabel: tabel.into(),
            nume: nume.into(),
            activ,
            evenimente: ["INSERT", "UPDATE", "DELETE"]
                .iter()
                .map(|f| EvenimentTrigger {
                    fel: f.to_string(),
                    primul: primul.contains(f),
                    ultimul: false,
                })
                .collect(),
        }
    }

    /// O baza dupa un upgrade facut cum scrie in ghid.
    fn buna() -> StareUpgrade {
        let mut triggere = vec![trigger("Document", "trgAltul", true, &[])];
        for (nume, fel) in ORDINE_PRIMUL {
            match triggere.iter_mut().find(|t| t.nume == nume) {
                Some(t) => {
                    for e in t.evenimente.iter_mut().filter(|e| e.fel == fel) {
                        e.primul = true;
                    }
                }
                None => triggere.push(trigger("Document", nume, true, &[fel])),
            }
        }
        StareUpgrade {
            colatie_server: COLATIE.into(),
            colatie_baza: COLATIE.into(),
            licensing_server: Some("CHARISMAERP:15151".into()),
            triggere,
        }
    }

    fn nivel(vs: &[Verificare], cod: &str) -> Nivel {
        vs.iter().find(|x| x.cod == cod).unwrap().nivel
    }

    #[test]
    fn baza_facuta_dupa_ghid_trece_tot() {
        let vs = verifica(&buna());
        assert_eq!(vs.len(), 5);
        for x in &vs {
            assert_eq!(x.nivel, Nivel::Ok, "{x:?}");
        }
    }

    #[test]
    fn colatia_gresita_e_eroare() {
        let mut s = buna();
        s.colatie_baza = "SQL_Latin1_General_CP1_CI_AS".into();
        s.colatie_server = String::new();
        let vs = verifica(&s);
        assert_eq!(nivel(&vs, "colatie_baza"), Nivel::Eroare);
        assert_eq!(nivel(&vs, "colatie_server"), Nivel::Eroare);
        assert_eq!(nivel(&vs, "ordine_triggere"), Nivel::Ok);
    }

    #[test]
    fn trigger_ramas_dezactivat_dupa_deployer_e_eroare() {
        let mut s = buna();
        s.triggere
            .push(trigger("DocumentDetail", "trgUitat", false, &[]));
        let vs = verifica(&s);
        let t = vs.iter().find(|x| x.cod == "triggere_document").unwrap();
        assert_eq!(t.nivel, Nivel::Eroare);
        assert!(
            t.detaliu.contains("DocumentDetail.trgUitat"),
            "{}",
            t.detaliu
        );
        // un trigger dezactivat pe alt tabel nu conteaza aici
        let mut s = buna();
        s.triggere
            .push(trigger("Partner", "trgAltTabel", false, &[]));
        assert_eq!(nivel(&verifica(&s), "triggere_document"), Nivel::Ok);
    }

    #[test]
    fn fara_triggere_pe_document_e_avertizare() {
        let s = StareUpgrade {
            colatie_server: COLATIE.into(),
            colatie_baza: COLATIE.into(),
            licensing_server: Some("x:15151".into()),
            triggere: vec![],
        };
        let vs = verifica(&s);
        assert_eq!(nivel(&vs, "triggere_document"), Nivel::Avertizare);
        assert_eq!(nivel(&vs, "ordine_triggere"), Nivel::Avertizare);
    }

    #[test]
    fn ordinea_nerefacuta_e_eroare_iar_un_trigger_lipsa_avertizare() {
        let mut s = buna();
        let t = s
            .triggere
            .iter_mut()
            .find(|t| t.nume == "trigger_DocumentSession_Insert")
            .unwrap();
        t.evenimente[0].primul = false;
        let vs = verifica(&s);
        let o = vs.iter().find(|x| x.cod == "ordine_triggere").unwrap();
        assert_eq!(o.nivel, Nivel::Eroare);
        assert!(o
            .detaliu
            .contains("trigger_DocumentSession_Insert (INSERT)"));

        let mut s = buna();
        s.triggere
            .retain(|t| t.nume != "trg_PriceListDetail_ValidTo");
        let o = verifica(&s)
            .into_iter()
            .find(|x| x.cod == "ordine_triggere")
            .unwrap();
        assert_eq!(o.nivel, Nivel::Avertizare);
        assert!(o.detaliu.starts_with("19 din 20"), "{}", o.detaliu);
    }

    #[test]
    fn numele_triggerelor_se_potrivesc_fara_majuscule() {
        let mut s = buna();
        for t in s.triggere.iter_mut() {
            t.nume = t.nume.to_uppercase();
        }
        assert_eq!(nivel(&verifica(&s), "ordine_triggere"), Nivel::Ok);
    }

    #[test]
    fn listele_lungi_se_scurteaza() {
        let l: Vec<String> = (0..8).map(|i| format!("t{i}")).collect();
        assert_eq!(scurt(&l[..2], 5), "t0, t1");
        assert_eq!(scurt(&l, 5), "t0, t1, t2, t3, t4 si inca 3");
    }

    #[test]
    fn licenta_pe_fiecare_forma() {
        assert_eq!(licenta(Some("CHARISMAERP:15151")).nivel, Nivel::Ok);
        assert_eq!(licenta(Some(" 10.0.0.5:15151 ")).nivel, Nivel::Ok);
        assert_eq!(licenta(Some("CHARISMAERP:15000")).nivel, Nivel::Avertizare);
        for rau in [
            None,
            Some(""),
            Some("CHARISMAERP"),
            Some(":15151"),
            Some("h:abc"),
        ] {
            assert_eq!(licenta(rau).nivel, Nivel::Eroare, "{rau:?}");
        }
    }

    #[test]
    fn porturile_inchise_sunt_avertizari_cu_rolul_lor() {
        let vs = porturi("SRV", &[(1433, true), (PORT_LICENTA, false)]);
        assert_eq!(vs[0].nivel, Nivel::Ok);
        assert_eq!(vs[0].cod, "port_1433");
        assert_eq!(vs[1].nivel, Nivel::Avertizare);
        assert!(vs[1].titlu.contains("License Server"));
        assert!(vs[1].detaliu.contains("SRV:15151"));
    }

    #[test]
    fn porturile_din_ghid_sunt_unice() {
        let mut p: Vec<u16> = PORTURI.iter().map(|(p, _)| *p).collect();
        p.sort_unstable();
        p.dedup();
        assert_eq!(p.len(), PORTURI.len());
        let mut o: Vec<_> = ORDINE_PRIMUL.to_vec();
        o.sort_unstable();
        o.dedup();
        assert_eq!(o.len(), ORDINE_PRIMUL.len());
    }

    #[test]
    fn nivelurile_se_ordoneaza_dupa_gravitate() {
        assert!(Nivel::Eroare > Nivel::Avertizare && Nivel::Avertizare > Nivel::Ok);
        assert_eq!(Nivel::Eroare.eticheta(), "EROARE");
        let j = serde_json::to_string(&Nivel::Avertizare).unwrap();
        assert_eq!(j, "\"avertizare\"");
    }
}
