//! Daca un port TCP raspunde: verificarea porturilor dintr-un ghid de
//! instalare (SQL Server 1433, serverul de aplicatie, License Server 15151).
//!
//! **Se strica astfel:** un firewall care arunca pachetele face ca verificarea
//! sa stea mult (de aia timeout-ul), sau un nume care nu se rezolva e luat
//! drept „port inchis". Al doilea are cod propriu, ca sa nu se confunde.

use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::eroare::{Eroare, Rezultat};

/// `true` daca cel putin o adresa a lui `gazda` accepta o conexiune TCP pe
/// `port` in `timeout`. Numele care nu se rezolva e eroare (`GM-PLAT-016`),
/// nu „inchis".
pub fn port_deschis(gazda: &str, port: u16, timeout: Duration) -> Rezultat<bool> {
    let adrese: Vec<_> = (gazda, port)
        .to_socket_addrs()
        .map_err(|e| Eroare::GazdaNerezolvata {
            gazda: gazda.to_string(),
            detaliu: e.to_string(),
        })?
        .collect();
    if adrese.is_empty() {
        return Err(Eroare::GazdaNerezolvata {
            gazda: gazda.to_string(),
            detaliu: "nicio adresa".into(),
        });
    }
    let deschis = adrese
        .iter()
        .any(|a| TcpStream::connect_timeout(a, timeout).is_ok());
    tracing::debug!(target: "gmotion::platforma", %gazda, port, deschis, "port verificat");
    Ok(deschis)
}

#[cfg(test)]
mod teste {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn portul_ascultat_e_deschis_iar_dupa_inchidere_nu() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        assert!(port_deschis("127.0.0.1", port, Duration::from_secs(2)).unwrap());
        drop(l);
        assert!(!port_deschis("127.0.0.1", port, Duration::from_secs(2)).unwrap());
    }

    #[test]
    fn gazda_care_nu_se_rezolva_are_cod_propriu() {
        let e = port_deschis("nu-exista.invalid", 1433, Duration::from_millis(500)).unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-016");
    }
}
