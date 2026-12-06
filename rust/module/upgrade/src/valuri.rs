//! Valurile de instalare: momentele in care multe obiecte s-au modificat
//! aproape deodata (deployer-ul, un upgrade vechi, un pachet de scripturi).
//!
//! **Se strica astfel:** un val ratat face ca obiectele lui sa para
//! personalizari (fals conflict); un val prea lacom (gol prea mare) inghite o
//! personalizare facuta in aceeasi zi. Pragurile sunt parametri si apar in
//! raport, ca sa se vada pe ce s-a decis.
//!
//! Inlocuieste intervalele scrise de mana in `comparatie baze de date.sql`
//! (`modify_date not between '2010-10-22 15:07:15' and ...`).

use serde::{Deserialize, Serialize};

/// Cand un grup de modificari e val de instalare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Praguri {
    /// Cel putin atatea obiecte intr-un grup.
    pub minim_obiecte: usize,
    /// Doua modificari consecutive raman in acelasi grup daca golul dintre
    /// ele e **sub** atatea secunde; la exact atat, grupul se rupe.
    pub gol_maxim_s: i64,
}

impl Default for Praguri {
    /// 50 de obiecte, 2 minute. In scriptul de mana valurile erau de 6-30 de
    /// secunde, cu sute de obiecte; o personalizare atinge cateva.
    fn default() -> Self {
        Praguri {
            minim_obiecte: 50,
            gol_maxim_s: 120,
        }
    }
}

/// Un val: primul si ultimul moment, ca text (`AAAA-LL-ZZ HH:MM:SS`), si cate
/// obiecte are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Val {
    pub inceput: String,
    pub sfarsit: String,
    pub obiecte: usize,
    #[serde(skip)]
    sec_inceput: i64,
    #[serde(skip)]
    sec_sfarsit: i64,
}

impl Val {
    /// Data `data` cade in val (capetele incluse).
    pub fn contine(&self, data: &str) -> bool {
        secunde(data).is_some_and(|s| s >= self.sec_inceput && s <= self.sec_sfarsit)
    }
}

/// `AAAA-LL-ZZ HH:MM:SS` (cum il da `db`, stil 120) in secunde de la
/// 1970-01-01. `None` pe orice alta forma: o data nestiuta nu intra in
/// niciun val, nu opreste analiza.
pub fn secunde(data: &str) -> Option<i64> {
    let b = data.trim().as_bytes();
    if b.len() != 19
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b' '
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let nr = |a: usize, z: usize| -> Option<i64> {
        let t = std::str::from_utf8(&b[a..z]).ok()?;
        if !t.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        t.parse().ok()
    };
    let (an, luna, zi) = (nr(0, 4)?, nr(5, 7)?, nr(8, 10)?);
    let (ora, min, sec) = (nr(11, 13)?, nr(14, 16)?, nr(17, 19)?);
    if !(1..=12).contains(&luna) || !(1..=31).contains(&zi) || ora > 23 || min > 59 || sec > 59 {
        return None;
    }
    Some(zile_de_la_epoca(an, luna, zi) * 86_400 + ora * 3600 + min * 60 + sec)
}

/// Zilele de la 1970-01-01 pana la data civila (algoritmul lui Howard
/// Hinnant), fara crate de date pentru o singura socoteala.
fn zile_de_la_epoca(an: i64, luna: i64, zi: i64) -> i64 {
    let a = if luna <= 2 { an - 1 } else { an };
    let era = a.div_euclid(400);
    let yoe = a - era * 400;
    let mp = (luna + 9) % 12;
    let doy = (153 * mp + 2) / 5 + zi - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Valurile din datele de modificare ale unei baze. Datele care nu se pot
/// citi sunt sarite. Rezultatul e in ordine cronologica.
pub fn valuri<'a>(date: impl IntoIterator<Item = &'a str>, p: &Praguri) -> Vec<Val> {
    let mut puncte: Vec<(i64, &str)> = date
        .into_iter()
        .filter_map(|d| secunde(d).map(|s| (s, d.trim())))
        .collect();
    puncte.sort_unstable();
    let mut out = Vec::new();
    let mut i = 0;
    while i < puncte.len() {
        let mut j = i;
        while j + 1 < puncte.len() && puncte[j + 1].0 - puncte[j].0 < p.gol_maxim_s {
            j += 1;
        }
        let n = j - i + 1;
        if n >= p.minim_obiecte.max(1) {
            out.push(Val {
                inceput: puncte[i].1.to_string(),
                sfarsit: puncte[j].1.to_string(),
                obiecte: n,
                sec_inceput: puncte[i].0,
                sec_sfarsit: puncte[j].0,
            });
        }
        i = j + 1;
    }
    out
}

#[cfg(test)]
mod teste {
    use super::*;

    /// `n` momente din `pas` in `pas` secunde, de la `start`.
    fn sir(start: &str, n: usize, pas: i64) -> Vec<String> {
        let s0 = secunde(start).unwrap();
        (0..n as i64).map(|k| din_secunde(s0 + k * pas)).collect()
    }

    fn din_secunde(s: i64) -> String {
        // inversul, doar pentru teste: cauta ziua liniar de la 2000
        let zi = s.div_euclid(86_400);
        let rest = s.rem_euclid(86_400);
        let mut an = 2000;
        while zile_de_la_epoca(an + 1, 1, 1) <= zi {
            an += 1;
        }
        let mut luna = 1;
        while luna < 12 && zile_de_la_epoca(an, luna + 1, 1) <= zi {
            luna += 1;
        }
        let z = zi - zile_de_la_epoca(an, luna, 1) + 1;
        format!(
            "{an:04}-{luna:02}-{z:02} {:02}:{:02}:{:02}",
            rest / 3600,
            rest % 3600 / 60,
            rest % 60
        )
    }

    fn p(minim: usize, gol: i64) -> Praguri {
        Praguri {
            minim_obiecte: minim,
            gol_maxim_s: gol,
        }
    }

    #[test]
    fn secunde_pe_date_cunoscute() {
        assert_eq!(secunde("1970-01-01 00:00:00"), Some(0));
        assert_eq!(secunde("1970-01-02 00:00:01"), Some(86_401));
        // 2000 e bisect, 1900 nu: 2000-03-01 vine dupa 29 februarie
        assert_eq!(
            secunde("2000-03-01 00:00:00").unwrap() - secunde("2000-02-28 00:00:00").unwrap(),
            2 * 86_400
        );
        assert_eq!(secunde("2023-03-29 11:32:17"), Some(1_680_089_537));
    }

    #[test]
    fn date_stricate_nu_dau_secunde() {
        for d in [
            "",
            "2023-03-29",
            "2023-03-29T11:32:17",
            "2023-13-01 00:00:00",
            "2023-03-29 24:00:00",
            "2023-03-29 11:32:1x",
            "29.03.2023 11:32:17",
        ] {
            assert_eq!(secunde(d), None, "{d:?}");
        }
    }

    #[test]
    fn un_val_se_gaseste_printre_modificari_rare() {
        let mut date = sir("2023-03-29 11:32:17", 60, 1);
        date.push("2021-05-04 10:00:00".into());
        date.push("2022-01-10 16:20:00".into());
        let v = valuri(date.iter().map(String::as_str), &Praguri::default());
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].obiecte, 60);
        assert_eq!(v[0].inceput, "2023-03-29 11:32:17");
        assert_eq!(v[0].sfarsit, "2023-03-29 11:33:16");
        assert!(v[0].contine("2023-03-29 11:32:40"));
        assert!(!v[0].contine("2023-03-29 11:33:17"));
        assert!(!v[0].contine("2022-01-10 16:20:00"));
    }

    #[test]
    fn exact_minimul_de_obiecte_e_val_unul_mai_putin_nu() {
        let date = sir("2020-05-20 11:24:00", 50, 2);
        assert_eq!(
            valuri(date.iter().map(String::as_str), &p(50, 120)).len(),
            1
        );
        assert_eq!(
            valuri(date[..49].iter().map(String::as_str), &p(50, 120)).len(),
            0
        );
    }

    #[test]
    fn golul_exact_rupe_valul_unul_mai_mic_nu() {
        // doua grupuri de cate 3, la 120 s unul de altul
        let mut date = sir("2020-05-20 11:00:00", 3, 1);
        date.extend(sir("2020-05-20 11:02:02", 3, 1));
        // ultimul din primul grup e 11:00:02; primul din al doilea, 11:02:02
        let v = valuri(date.iter().map(String::as_str), &p(3, 120));
        assert_eq!(v.len(), 2);
        let v = valuri(date.iter().map(String::as_str), &p(3, 121));
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].obiecte, 6);
    }

    #[test]
    fn datele_lipsa_sau_stricate_sunt_sarite() {
        let mut date = sir("2020-05-20 11:00:00", 3, 1);
        date.push("".into());
        date.push("nu e data".into());
        let v = valuri(date.iter().map(String::as_str), &p(3, 120));
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].obiecte, 3);
    }

    #[test]
    fn ordinea_de_intrare_nu_conteaza() {
        let mut date = sir("2020-05-20 11:00:00", 5, 3);
        date.reverse();
        let v = valuri(date.iter().map(String::as_str), &p(5, 120));
        assert_eq!(v[0].inceput, "2020-05-20 11:00:00");
        assert_eq!(v[0].sfarsit, "2020-05-20 11:00:12");
    }

    #[test]
    fn fara_date_fara_valuri() {
        assert!(valuri(std::iter::empty(), &Praguri::default()).is_empty());
    }
}
