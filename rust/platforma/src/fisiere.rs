//! Citirea unui fisier de text scris de om: un `.sql` dat in panoul de
//! comparare offline sau pe linia de comanda.
//!
//! **Se strica astfel:** un fisier care nu e text (un `.bak` redenumit) sau
//! unul in UTF-16 (asa salveaza SSMS cand se alege „Unicode") ar intra in
//! comparare ca o insiruire de caractere de control, si fiecare linie ar
//! iesi diferita. Sta aici, nu in `app` si nici in `cli`, fiindca amandoua
//! citesc acelasi fisier si trebuie sa-l citeasca la fel (CLAUDE.md §3).

use std::path::Path;

use crate::eroare::{Eroare, Rezultat};

/// Textul unui fisier, din UTF-8 sau din UTF-16 cu BOM. BOM-ul nu ramane in
/// sir: ar fi primul „caracter" al primei linii si ar face-o diferita.
pub fn citeste_text(cale: &Path) -> Rezultat<String> {
    let octeti = std::fs::read(cale).map_err(|e| Eroare::CitireFisier {
        cale: cale.display().to_string(),
        detaliu: e.to_string(),
    })?;
    let text = match octeti.as_slice() {
        [0xFF, 0xFE, rest @ ..] => Some(utf16(rest, false)),
        [0xFE, 0xFF, rest @ ..] => Some(utf16(rest, true)),
        _ => String::from_utf8(octeti).ok(),
    };
    match text {
        Some(t) => Ok(t.trim_start_matches('\u{feff}').to_string()),
        None => Err(Eroare::FisierNuEText {
            cale: cale.display().to_string(),
        }),
    }
}

fn utf16(octeti: &[u8], mare: bool) -> String {
    let unitati: Vec<u16> = octeti
        .chunks_exact(2)
        .map(|c| {
            if mare {
                u16::from_be_bytes([c[0], c[1]])
            } else {
                u16::from_le_bytes([c[0], c[1]])
            }
        })
        .collect();
    String::from_utf16_lossy(&unitati)
}

#[cfg(test)]
mod teste {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Numele fisierului are contor propriu: testele ruleaza in paralel in
    /// acelasi proces, si un nume previzibil e stare partajata.
    fn scrie(ce: &[u8]) -> std::path::PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("gmotion-fisiere-{}", std::process::id()));
        std::fs::create_dir_all(&d).expect("directorul de test");
        let c = d.join(format!("x{}.sql", N.fetch_add(1, Ordering::Relaxed)));
        std::fs::write(&c, ce).expect("fisierul de test");
        c
    }

    #[test]
    fn citeste_utf8_si_utf16_cu_bom() {
        assert_eq!(citeste_text(&scrie(b"SELECT 1\n")).unwrap(), "SELECT 1\n");

        let mut le = vec![0xFF, 0xFE];
        for u in "SELECT 2".encode_utf16() {
            le.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(citeste_text(&scrie(&le)).unwrap(), "SELECT 2");

        let mut be = vec![0xFE, 0xFF];
        for u in "SELECT 3".encode_utf16() {
            be.extend_from_slice(&u.to_be_bytes());
        }
        assert_eq!(citeste_text(&scrie(&be)).unwrap(), "SELECT 3");

        // BOM-ul UTF-8 nu ramane in prima linie
        let mut bom8 = vec![0xEF, 0xBB, 0xBF];
        bom8.extend_from_slice(b"SELECT 4");
        assert_eq!(citeste_text(&scrie(&bom8)).unwrap(), "SELECT 4");
    }

    #[test]
    fn fisierul_care_nu_e_text_si_cel_lipsa_spun_de_ce() {
        let e = citeste_text(&scrie(&[0x00, 0xFF, 0xFE, 0x9F])).unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-017");
        let d = std::env::temp_dir().join(format!("gmotion-fisiere-{}", std::process::id()));
        let e = citeste_text(&d.join("nu-exista.sql")).unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-016");
    }
}
