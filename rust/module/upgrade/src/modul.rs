//! Declaratia modulului catre platforma.
//!
//! **Se strica astfel:** modulul nu se inregistreaza, sau isi declara o metoda
//! care se ciocneste cu una comuna. Ambele sunt prinse de `Registru` la
//! inregistrare, deci la pornire, nu la rulare.

use gmotion_platforma::{CerinteBaze, Ecran, Modul};

/// Ecranele modulului. Fereastra nu exista inca (etapa E din
/// `cercetare/upgrade-analiza.md`); deocamdata se lucreaza din `cli`.
const ECRANE: [Ecran; 1] = [Ecran {
    id: "analiza",
    titlu: "Analiza upgrade",
}];

/// Metodele specifice, publicate de platforma drept `upgrade/<metoda>`.
const METODE: [&str; 2] = ["analiza", "verifica"];

#[derive(Debug, Default, Clone, Copy)]
pub struct ModulUpgrade;

impl Modul for ModulUpgrade {
    fn nume(&self) -> &str {
        crate::NUME
    }
    fn titlu(&self) -> &str {
        "Upgrade CORE"
    }
    fn iconita(&self) -> &str {
        "arrow-up-circle"
    }
    /// MARTOR si UPGRADE, obiectele potrivite pe nume.
    fn cerinte(&self) -> CerinteBaze {
        CerinteBaze::DouaCuMapare
    }
    fn ecrane(&self) -> &[Ecran] {
        &ECRANE
    }
    fn ecran_intrare(&self) -> &str {
        "analiza"
    }
    fn metode(&self) -> &[&'static str] {
        &METODE
    }
}

#[cfg(test)]
mod teste {
    use super::*;
    use gmotion_platforma::{Registru, Ruta, METODE_PLATFORMA};

    #[test]
    fn se_inregistreaza_si_se_ruteaza() {
        let mut r = Registru::nou();
        r.inregistreaza(Box::new(ModulUpgrade)).unwrap();
        assert_eq!(r.nume_module(), ["upgrade"]);
        match r.ruteaza("upgrade/analiza").unwrap() {
            Ruta::Modul { metoda, .. } => assert_eq!(metoda, "analiza"),
            Ruta::Platforma(_) => panic!("analiza nu e metoda de platforma"),
        }
    }

    #[test]
    fn nicio_metoda_nu_calca_platforma() {
        for m in METODE {
            assert!(
                !METODE_PLATFORMA.contains(&m),
                "{m} e deja oferita de platforma"
            );
        }
    }

    #[test]
    fn cere_exact_martor_si_upgrade() {
        let m = ModulUpgrade;
        assert!(m
            .cerinte()
            .verifica(m.nume(), "MARTOR", &["UPGRADE".into()])
            .is_ok());
        assert!(m.cerinte().verifica(m.nume(), "MARTOR", &[]).is_err());
        assert!(m
            .cerinte()
            .verifica(m.nume(), "MARTOR", &["A".into(), "B".into()])
            .is_err());
    }
}
