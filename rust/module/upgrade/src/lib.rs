//! Modulul 2: analiza unui upgrade CharismaERP CORE.
//!
//! Doua copii ale aceleiasi baze de productie: MARTOR (cum era inainte) si
//! UPGRADE (dupa deployer). Modulul spune ce obiecte personalizate de client
//! a suprascris deployer-ul, din datele de modificare si din tabela de audit
//! DDL. Inlocuieste scriptul „comparatie baze de date" facut de mana.
//!
//! **Se strica astfel:** un obiect standard iese „custom" (fals conflict) sau
//! o personalizare suprascrisa iese „standard" (pierdere tacuta). Al doilea e
//! cel grav; testele din `clasificare` il urmaresc intai.

pub mod clasificare;
pub mod export;
pub mod modul;
pub mod pachet;
pub mod valuri;
pub mod verificari;

pub use clasificare::{analizeaza, Analiza, Clasa, Rand, DEPLOYER};
pub use export::csv;
pub use modul::ModulUpgrade;
pub use pachet::{construieste, verifica_pachet, IntrarePachet, Manifest, Pachet};
pub use valuri::{secunde, valuri, Praguri, Val};
pub use verificari::{porturi, verifica, verifica_in, Nivel, Verificare, PORTURI};

/// Numele modulului in registru si in spatiul de nume al sesiunilor.
pub const NUME: &str = "upgrade";
