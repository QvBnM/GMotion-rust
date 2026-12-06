//! Raportul analizei ca CSV pentru Excel (ce facea azi „rezultatul in
//! Excel" din ghidul de upgrade).
//!
//! **Se strica astfel:** Excel deschide totul pe o coloana sau ia un nume drept
//! formula. Campurile trec prin `gmotion_platforma::csv`, ca la lista din
//! modulul 1.

use gmotion_platforma::csv::{camp, BOM, SEPARATOR};

use crate::clasificare::Analiza;

const CAP: [&str; 7] = [
    "Obiect",
    "Tip",
    "Clasa",
    "Modificat MARTOR",
    "Modificat UPGRADE",
    "Programe noi",
    "Motive",
];

/// Octetii fisierului: BOM, capul de tabel si un rand pe obiect, in ordinea
/// din raport (conflictele intai). Scrierea pe disc e a apelantului.
pub fn csv(a: &Analiza) -> Vec<u8> {
    let mut out = BOM.to_vec();
    out.extend_from_slice(CAP.join(SEPARATOR).as_bytes());
    out.extend_from_slice(b"\r\n");
    for r in &a.randuri {
        let rand = [
            camp(&r.id),
            camp(&r.tip),
            camp(r.clasa.eticheta()),
            camp(r.modificat_martor.as_deref().unwrap_or("")),
            camp(r.modificat_upgrade.as_deref().unwrap_or("")),
            camp(&r.programe_noi.join(", ")),
            camp(&r.motive.join("; ")),
        ];
        out.extend_from_slice(rand.join(SEPARATOR).as_bytes());
        out.extend_from_slice(b"\r\n");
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

    #[test]
    fn un_rand_pe_obiect_cu_bom_si_motivele_intr_o_celula() {
        let mut formula = ob("pFormula", "SELECT 1", "2024-06-11 09:15:00");
        formula.schema = "=HYPERLINK(1)".into();
        let martor = vec![ob("pClient", "SELECT 1", "2024-06-11 09:15:00"), formula];
        let upgrade = vec![ob("pClient", "SELECT 2", "2026-12-01 10:00:00")];
        let a = analizeaza(&martor, &[], &upgrade, &[], &Praguri::default());
        let brut = csv(&a);
        assert!(brut.starts_with(BOM));
        let text = String::from_utf8(brut[3..].to_vec()).unwrap();
        let linii: Vec<&str> = text.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(linii.len(), 3, "{text}");
        assert!(linii[0].starts_with("Obiect;Tip;Clasa"));
        assert!(linii[1].starts_with("dbo.pClient;P;custom suprascris;"));
        // motivele au `;` intre ele, deci celula e intre ghilimele
        assert!(linii[1].ends_with('"'), "{}", linii[1]);
        // un nume care incepe cu `=` (vine din baza) nu devine formula
        assert!(
            linii[2].starts_with("'=HYPERLINK(1).pFormula"),
            "{}",
            linii[2]
        );
    }
}
