//! Campurile CSV pentru Excel, comune tuturor modulelor care exporta.
//!
//! **Se strica astfel:** o celula devine formula in Excel, sau un camp cu `;`
//! rupe randul. Sta aici de cand exporta doua module (lista din
//! `diff-obiecte`, analiza din `upgrade`): un al doilea fel de a scapa
//! campurile ar fi uitat neutralizarea formulelor.

/// Byte Order Mark UTF-8. Fara el, Excel citeste fisierul ca ANSI si strica
/// diacriticele.
pub const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// Separatorul pe care il asteapta Excel in setarile romanesti.
pub const SEPARATOR: &str = ";";

/// Un camp CSV: se pun ghilimele doar daca e nevoie, iar ghilimelele din
/// continut se dubleaza.
///
/// Un camp care incepe cu `=`, `+`, `-`, `@`, tab sau CR e luat de Excel drept
/// formula (`=HYPERLINK(...)`, `@SUM(...)`); numele de baze si obiecte vin din
/// baze sau din instantanee, deci nu sunt de incredere. Primeste un apostrof
/// in fata, cum recomanda OWASP. Gasit la audit.
pub fn camp(v: &str) -> String {
    let neutralizat;
    let v = if v.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        neutralizat = format!("'{v}");
        neutralizat.as_str()
    } else {
        v
    };
    if v.contains(';') || v.contains('"') || v.contains('\n') || v.contains('\r') {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    /// Regresie din audit: `@SUM(1+1)` ajungea brut intr-o celula.
    #[test]
    fn formulele_nu_ajung_in_excel() {
        for v in ["=HYPERLINK(\"http://x\")", "@SUM(1+1)", "+1", "-2", "\tx"] {
            assert!(
                camp(v).trim_start_matches('"').starts_with('\''),
                "{v:?} -> {:?}",
                camp(v)
            );
        }
        assert_eq!(camp("dbo.pNormal"), "dbo.pNormal");
    }

    #[test]
    fn separatorul_si_ghilimelele_sunt_protejate() {
        assert_eq!(camp("a;b"), "\"a;b\"");
        assert_eq!(camp("x \"y\""), "\"x \"\"y\"\"\"");
        assert_eq!(camp("l1\nl2"), "\"l1\nl2\"");
        assert_eq!(BOM.len(), 3);
        assert_eq!(SEPARATOR, ";");
    }
}
