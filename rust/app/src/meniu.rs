//! Ce se vede inainte de prima comparare: meniul, ecranele „in curand", si
//! conectarea. Aici sta doar starea; desenarea e in `main.rs`.
//!
//! **Se strica astfel:** categoriile ajung sa fie o lista scrisa de mana in
//! interfata, si atunci un modul nou inregistrat la platforma nu apare in
//! meniu. De-aia lista pleaca de la [`gmotion_platforma::Registru`]: ce e
//! inregistrat e disponibil, restul sunt directiile declarate aici ca
//! viitoare, intr-un singur loc.

use gmotion_fereastra::texte::{categorie, Limba, TexteCategorie};

/// Directiile care nu sunt (inca) module. Ordinea lor e ordinea din meniu,
/// dupa modulele inregistrate.
const VIITOARE: [&str; 3] = ["kit-sql", "analiza-initiala", "configurare"];

/// O categorie din meniu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Categorie {
    /// Identitatea: numele modulului, sau al directiei viitoare.
    pub id: String,
    /// Exista azi (e un modul inregistrat) sau nu inca.
    pub disponibila: bool,
}

impl Categorie {
    /// Textele ei in limba ceruta. Un modul inregistrat fara texte se vede cu
    /// `id`-ul lui, ca sa nu dispara din meniu fara urma.
    pub fn texte(&self, l: Limba) -> TexteCategorie {
        categorie(&self.id, l).unwrap_or(TexteCategorie {
            titlu: "?",
            descriere: "",
            explicatie: "",
        })
    }
}

/// Unde suntem inainte de prima comparare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pornire {
    /// Intrarea: marca si pasii de pornire, o data pe sesiune. Se sare cu
    /// orice tasta sau clic.
    Intrare,
    Meniu,
    /// Ecranul unei directii care nu exista inca (indicele in `categorii`).
    Curand(usize),
    /// Conectarea: ecranul de pana acum.
    Conectare,
}

#[derive(Debug, Clone)]
pub struct Meniu {
    pub unde: Pornire,
    pub ales: usize,
    /// Cati pasi de pornire s-au aratat pana acum, in intrare.
    pas: usize,
    categorii: Vec<Categorie>,
}

impl Meniu {
    /// Meniul, cu modulele inregistrate puse primele.
    pub fn nou(module: &[&str]) -> Self {
        let mut categorii: Vec<Categorie> = module
            .iter()
            .map(|m| Categorie {
                id: (*m).to_string(),
                disponibila: true,
            })
            .collect();
        for v in VIITOARE {
            // o directie care a devenit modul nu se mai adauga a doua oara
            if categorii.iter().any(|c| c.id == v) {
                continue;
            }
            categorii.push(Categorie {
                id: v.to_string(),
                disponibila: false,
            });
        }
        Meniu {
            unde: Pornire::Intrare,
            ales: 0,
            pas: 0,
            categorii,
        }
    }

    /// Cati pasi de pornire s-au aratat. Cat tine intrarea, creste cu unul
    /// la fiecare bataie de ceas.
    pub fn pas(&self) -> usize {
        self.pas
    }

    /// Urmatorul pas al intrarii. Intoarce `true` cat mai e de aratat;
    /// `false` cand intrarea s-a terminat si se trece in meniu.
    pub fn bate(&mut self, pasi: usize) -> bool {
        if self.unde != Pornire::Intrare {
            return false;
        }
        if self.pas < pasi {
            self.pas += 1;
            return true;
        }
        self.unde = Pornire::Meniu;
        false
    }

    /// Orice tasta sau clic in timpul intrarii: se trece in meniu pe loc.
    /// Intoarce `true` daca intrarea chiar rula (deci nu s-a sarit altceva).
    pub fn sari_intrarea(&mut self) -> bool {
        if self.unde != Pornire::Intrare {
            return false;
        }
        self.unde = Pornire::Meniu;
        true
    }

    /// Meniul pornit direct in conectare (`--fara-meniu`).
    pub fn direct_in_conectare(module: &[&str]) -> Self {
        Meniu {
            unde: Pornire::Conectare,
            ..Meniu::nou(module)
        }
    }

    pub fn categorii(&self) -> &[Categorie] {
        &self.categorii
    }

    /// Muta alegerea, fara sa iasa din lista. Tastele `1`-`4` si sagetile duc
    /// aici; o alegere in afara listei ar lasa meniul fara rand aprins.
    pub fn alege(&mut self, i: i32) {
        let ultim = self.categorii.len().saturating_sub(1) as i32;
        self.ales = i.clamp(0, ultim) as usize;
    }

    /// Deschide categoria `i`: cele disponibile duc in fluxul lor, celelalte
    /// la ecranul „in curand". Intoarce `true` daca a plecat din meniu.
    pub fn deschide(&mut self, i: usize) -> bool {
        let Some(c) = self.categorii.get(i) else {
            return false;
        };
        self.ales = i;
        self.unde = if c.disponibila {
            Pornire::Conectare
        } else {
            Pornire::Curand(i)
        };
        true
    }

    /// Inapoi in meniu, de pe orice ecran de dinainte de comparare.
    pub fn inapoi(&mut self) {
        self.unde = Pornire::Meniu;
    }

    /// Categoria al carei ecran „in curand" e deschis acum.
    pub fn in_curand(&self) -> Option<&Categorie> {
        match self.unde {
            Pornire::Curand(i) => self.categorii.get(i),
            _ => None,
        }
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    fn meniu() -> Meniu {
        Meniu::nou(&["diff-obiecte"])
    }

    #[test]
    fn modulele_inregistrate_vin_primele_si_sunt_disponibile() {
        let m = meniu();
        assert_eq!(m.categorii()[0].id, "diff-obiecte");
        assert!(m.categorii()[0].disponibila);
        assert_eq!(m.categorii().len(), 1 + VIITOARE.len());
        assert!(m.categorii()[1..].iter().all(|c| !c.disponibila));
    }

    #[test]
    fn un_modul_nou_apare_in_meniu_fara_sa_se_atinga_meniul() {
        // exact rostul pornirii de la registru
        let m = Meniu::nou(&["diff-obiecte", "upgrade"]);
        assert!(m
            .categorii()
            .iter()
            .any(|c| c.id == "upgrade" && c.disponibila));
    }

    #[test]
    fn o_directie_devenita_modul_nu_se_dubleaza() {
        let m = Meniu::nou(&["diff-obiecte", "configurare"]);
        assert_eq!(
            m.categorii()
                .iter()
                .filter(|c| c.id == "configurare")
                .count(),
            1
        );
        assert!(
            m.categorii()
                .iter()
                .find(|c| c.id == "configurare")
                .unwrap()
                .disponibila
        );
    }

    #[test]
    fn intrarea_ruleaza_o_data_si_apoi_se_intra_in_meniu() {
        let mut m = meniu();
        assert_eq!(m.unde, Pornire::Intrare, "intrarea e prima");
        for i in 1..=3 {
            assert!(m.bate(3), "mai sunt pasi");
            assert_eq!(m.pas(), i);
        }
        assert!(!m.bate(3), "dupa ultimul pas, intrarea se termina");
        assert_eq!(m.unde, Pornire::Meniu);
        // o bataie in plus nu scoate din meniu
        assert!(!m.bate(3));
        assert_eq!(m.unde, Pornire::Meniu);
    }

    #[test]
    fn orice_tasta_sare_intrarea_o_singura_data() {
        let mut m = meniu();
        assert!(m.sari_intrarea(), "intrarea rula");
        assert_eq!(m.unde, Pornire::Meniu);
        assert!(!m.sari_intrarea(), "a doua oara nu mai are ce sari");
    }

    #[test]
    fn fara_pasi_intrarea_nu_blocheaza() {
        // daca pornirea n-a avut nimic de raportat, intrarea se incheie
        let mut m = meniu();
        assert!(!m.bate(0));
        assert_eq!(m.unde, Pornire::Meniu);
    }

    #[test]
    fn alegerea_nu_iese_din_lista() {
        let mut m = meniu();
        m.alege(-3);
        assert_eq!(m.ales, 0);
        m.alege(99);
        assert_eq!(m.ales, m.categorii().len() - 1);
    }

    #[test]
    fn disponibila_duce_in_conectare_iar_restul_in_curand() {
        let mut m = meniu();
        m.sari_intrarea();
        assert!(m.deschide(0));
        assert_eq!(m.unde, Pornire::Conectare);
        m.inapoi();
        assert_eq!(m.unde, Pornire::Meniu);
        assert!(m.deschide(2));
        assert_eq!(m.unde, Pornire::Curand(2));
        assert_eq!(m.in_curand().unwrap().id, "analiza-initiala");
    }

    #[test]
    fn un_indice_in_afara_listei_nu_schimba_ecranul() {
        let mut m = meniu();
        m.sari_intrarea();
        assert!(!m.deschide(99));
        assert_eq!(m.unde, Pornire::Meniu);
    }

    #[test]
    fn fiecare_categorie_are_texte_in_ambele_limbi() {
        for c in meniu().categorii() {
            for l in [Limba::Romana, Limba::Engleza] {
                assert_ne!(c.texte(l).titlu, "?", "{} nu are texte in {l:?}", c.id);
            }
        }
    }

    #[test]
    fn pornirea_directa_sare_meniul() {
        let m = Meniu::direct_in_conectare(&["diff-obiecte"]);
        assert_eq!(m.unde, Pornire::Conectare);
        assert_eq!(m.categorii().len(), 1 + VIITOARE.len());
    }
}
