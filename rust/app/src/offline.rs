//! Compararea offline (etapa 45): doua texte lipite, comparate pe ecranul
//! lor, cu diferentele pe cele doua panouri, fara lista. Tine perechea de
//! acum, sesiunea in care se scrie si limitele.
//!
//! Categoria de bug: sesiuni care se inmultesc (pana la etapa 45 un text
//! schimbat facea alta sesiune), texte pierdute la redeschidere, o pereche
//! uriasa care ingheata fereastra, sesiuni care se aduna pe disc fara capat.

use std::collections::HashSet;
use std::sync::mpsc;

use gmotion_fereastra::model_editor::{self, ModelEditor, RezumatLinii};

use gmotion_core::Limba;
use gmotion_fereastra::model_conectare::Recenta;
use gmotion_modul_diff_obiecte as modul;
use gmotion_platforma::{Sesiune, Sesiuni};

/// Cate sesiuni offline se tin. A 11-a o sterge pe cea mai veche (Mihai,
/// 2026-12-10).
pub const MAX_SESIUNI: usize = 10;

/// Cel mai lung text primit intr-un panou. Peste, compararea se refuza cu
/// mesaj: o pereche de 2 MB se compara inca in timp rezonabil, una mai mare
/// ar tine fereastra ocupata.
pub const MAX_OCTETI: usize = 2 * 1024 * 1024;

/// Serverul sub care se scriu sesiunile offline, acelasi in orice limba.
/// Cele de dinainte de etapa 45 au serverul in limba de atunci; se citesc
/// tot din randul lor (server + referinta), deci raman deschizibile.
pub const SERVER: &str = "offline";

/// Unde stau in sesiune textele, numele dat automat si ordinea.
const CHEIE: &str = "offline";

/// Perechea de pe ecranul offline.
#[derive(Debug, Default)]
pub struct Offline {
    /// Sesiunea in care scrie perechea: `(server, referinta)`. `None` =
    /// pereche noua, nescrisa inca. Compara pe un text schimbat scrie tot
    /// aici, nu face alta sesiune.
    pub cheie: Option<(String, String)>,
    /// Titlul perechii: obiectul din cod, numele dat de om sau „Sesiune N".
    pub nume: String,
    /// Panourile arata diferentele (`true`) sau textul de editat.
    pub arata_diferente: bool,
    /// Textele comparate ultima data: din ele se fac diferentele.
    pub texte: (String, String),
    /// Mesajul pentru om, cand compararea s-a refuzat.
    pub eroare: String,
    /// Textele de pus in panouri la urmatoarea desenare. Fereastra tine ce
    /// scrie omul; Rust le schimba doar la deschiderea unei sesiuni sau la o
    /// pereche noua, altfel ar sterge ce se tasteaza.
    pub de_pus: Option<(String, String)>,
    /// Sesiunile comparate de cand ruleaza aplicatia: acelea se redeschid pe
    /// diferente, restul cu textele in panouri (Mihai, 2026-12-10).
    comparate: HashSet<(String, String)>,
    /// Diferentele textelor comparate, cand s-au calculat. Pe 2 MB modelul
    /// costa secunde, deci se face pe alt fir (`porneste_calculul`).
    gata: Option<Diferente>,
    /// Calculul care ruleaza: generatia lui si de unde vine rezultatul.
    calcul: Option<(u64, mpsc::Receiver<Diferente>)>,
    /// Creste la fiecare calcul pornit: un rezultat vechi, sosit dupa ce
    /// omul a comparat altceva, se arunca.
    generatie: u64,
    /// Textele din care s-a pornit ultimul calcul.
    texte_calculate: (String, String),
    /// Numele dat automat perechii de acum: daca omul n-a redenumit-o, un
    /// Compara nou il poate schimba (alt obiect in cod).
    nume_auto: String,
    /// Firul care scrie sesiunile offline, pornit la prima scriere.
    scriitor: Option<Scriitor>,
}

/// Coada de scriere a sesiunilor offline.
#[derive(Debug)]
struct Scriitor {
    coada: mpsc::Sender<Sesiune>,
    gata: mpsc::Receiver<()>,
    /// cate scrieri au plecat si nu s-au terminat
    in_zbor: usize,
    /// scrieri asteptate de `termina_scrierile`, inca nespuse barei
    terminate: bool,
}

/// Diferentele unei perechi, gata de desenat.
#[derive(Debug)]
pub struct Diferente {
    /// A cata comparare: fereastra reface randurile doar cand se schimba.
    pub generatie: u64,
    pub model: ModelEditor,
    pub rezumat: RezumatLinii,
}

impl Offline {
    pub fn noua() -> Self {
        Self::default()
    }

    /// O pereche goala, fara sesiune: urmatorul Compara face una noua.
    pub fn pereche_noua(&mut self) {
        self.cheie = None;
        self.nume = String::new();
        self.nume_auto = String::new();
        self.arata_diferente = false;
        self.texte = Default::default();
        self.eroare = String::new();
        self.de_pus = Some(Default::default());
    }

    /// Un text a intrat intr-un panou din fisier sau instantaneu (sau nu s-a
    /// putut citi): panourile trec pe text, ca sa se vada ce a intrat.
    pub fn text_adus(&mut self, r: Result<(), String>) {
        match r {
            Ok(()) => {
                self.eroare = String::new();
                self.arata_diferente = false;
            }
            Err(e) => self.eroare = e,
        }
    }

    /// Panourile se intorc la text, cu ce s-a comparat ultima data.
    pub fn editeaza(&mut self) {
        self.arata_diferente = false;
    }

    /// Compara cele doua texte si le scrie in sesiunea perechii (una noua,
    /// daca perechea n-are). `recente` e lista din bara: din ea se iau
    /// numele, fara sa se citeasca discul. Scrierea (criptare, disc,
    /// curatarea peste [`MAX_SESIUNI`]) merge pe firul ei: pe 2 MB costa
    /// sute de milisecunde, iar fereastra nu asteapta (`verifica_scrierile`).
    /// `Err` cu mesajul pentru om; atunci nu se scrie nimic.
    pub fn compara(
        &mut self,
        sesiuni: &Sesiuni,
        recente: &[Recenta],
        a: &str,
        b: &str,
        l: Limba,
    ) -> Result<(), String> {
        if a.trim().is_empty() || b.trim().is_empty() {
            return Err(self.refuza(l.alege(
                "lipeste cod in ambele panouri",
                "paste code into both panels",
            )));
        }
        if a.len() > MAX_OCTETI || b.len() > MAX_OCTETI {
            return Err(self.refuza(&format!(
                "{} {} MB",
                l.alege(
                    "textul e prea mare pentru compararea offline; cel mult",
                    "the text is too large for an offline comparison; at most"
                ),
                MAX_OCTETI / (1024 * 1024)
            )));
        }
        let offline: Vec<&Recenta> = recente
            .iter()
            .filter(|r| r.auth == crate::stare::AUTH_OFFLINE)
            .collect();
        let (server, referinta) = match &self.cheie {
            Some(c) => c.clone(),
            None => (SERVER.to_string(), referinta_noua(&offline)),
        };
        // numele automat: obiectul din cod, altfel „Sesiune N" (pastrat la
        // urmatoarele Compara ale aceleiasi perechi). Un nume dat de om
        // (redenumirea din bara) ramane.
        let sesiune_n = |n: &str| n.starts_with("Sesiune ") || n.starts_with("Session ");
        let auto = match modul::obiect_din_cod(&[inceput(b), inceput(a)]) {
            Some((schema, nume, _)) => format!("{schema}.{nume}"),
            None if self.cheie.is_some() && sesiune_n(&self.nume_auto) => self.nume_auto.clone(),
            None => format!("{} {}", l.alege("Sesiune", "Session"), numar_nou(&offline)),
        };
        let actual = offline
            .iter()
            .find(|r| r.server == server && r.sursa == referinta)
            .map(|r| r.nume.clone())
            .unwrap_or_default();
        let nume = if actual.trim().is_empty() || actual == self.nume_auto {
            auto.clone()
        } else {
            actual
        };
        let mut s = Sesiune::noua(
            server.clone(),
            crate::stare::AUTH_OFFLINE,
            referinta.clone(),
            gmotion_platforma::timp::acum(),
        );
        s.nume = nume.clone();
        s.date.insert(
            CHEIE.to_string(),
            serde_json::json!({
                "sursa": a,
                "tinta": b,
                "nume": auto,
                "ordine": ordine_acum(),
            }),
        );
        self.scrie(sesiuni, s);
        let cheie = (server, referinta);
        self.nume = nume;
        self.nume_auto = auto;
        self.texte = (a.to_string(), b.to_string());
        self.eroare = String::new();
        self.arata_diferente = true;
        self.comparate.insert(cheie.clone());
        self.cheie = Some(cheie);
        self.porneste_calculul();
        tracing::info!(
            target: "gmotion::app",
            octeti = a.len() + b.len(),
            nume = %self.nume,
            "comparare offline"
        );
        Ok(())
    }

    /// Pe ceasul ferestrei: s-a terminat vreo scriere? `true` = bara se
    /// reface (sesiunea noua apare, una veche peste limita dispare).
    pub fn verifica_scrierile(&mut self) -> bool {
        let Some(w) = self.scriitor.as_mut() else {
            return false;
        };
        let mut gata = std::mem::take(&mut w.terminate);
        while w.gata.try_recv().is_ok() {
            w.in_zbor = w.in_zbor.saturating_sub(1);
            gata = true;
        }
        gata
    }

    /// Asteapta scrierile pornite: la inchidere (altfel firul moare cu
    /// procesul) si inainte de a sterge sau redenumi o sesiune din bara
    /// (altfel o scriere intarziata ar readuce-o).
    pub fn termina_scrierile(&mut self) {
        let Some(w) = self.scriitor.as_mut() else {
            return;
        };
        while w.in_zbor > 0 {
            if w.gata.recv().is_err() {
                break;
            }
            w.in_zbor -= 1;
            // bara afla de ele la urmatorul `verifica_scrierile`
            w.terminate = true;
        }
    }

    /// Pune sesiunea in coada firului de scriere (pornit la prima scriere).
    /// Un singur fir, deci scrierile ajung pe disc in ordinea apasarilor.
    fn scrie(&mut self, sesiuni: &Sesiuni, s: Sesiune) {
        if self.scriitor.is_none() {
            let (tx, rx) = mpsc::channel::<Sesiune>();
            let (tx_gata, gata) = mpsc::channel::<()>();
            let copie = sesiuni.clone();
            let pornit = std::thread::Builder::new()
                .name("gmotion-offline-scriere".into())
                .spawn(move || {
                    for s in rx {
                        if let Err(e) = copie.salveaza(&s) {
                            // compararea se vede oricum; lipseste doar randul din bara
                            tracing::warn!(target: "gmotion::app", eroare = %e, "sesiunea offline nu s-a scris");
                        }
                        curata(&copie, &(s.server.clone(), s.referinta.clone()));
                        let _ = tx_gata.send(());
                    }
                });
            match pornit {
                Ok(_) => {
                    self.scriitor = Some(Scriitor {
                        coada: tx,
                        gata,
                        in_zbor: 0,
                        terminate: false,
                    })
                }
                Err(e) => {
                    tracing::warn!(target: "gmotion::app", eroare = %e, "nu pot porni scrierea offline; scriu pe loc");
                    if let Err(e) = sesiuni.salveaza(&s) {
                        tracing::warn!(target: "gmotion::app", eroare = %e, "sesiunea offline nu s-a scris");
                    }
                    curata(sesiuni, &(s.server.clone(), s.referinta.clone()));
                    return;
                }
            }
        }
        if let Some(w) = self.scriitor.as_mut() {
            if w.coada.send(s).is_ok() {
                w.in_zbor += 1;
            }
        }
    }

    /// Deschide sesiunea `(server, referinta)` din bara: textele ei ajung in
    /// panouri; daca a fost comparata de cand ruleaza aplicatia, se arata
    /// direct diferentele. `false` daca sesiunea nu mai are textele.
    pub fn deschide(&mut self, sesiuni: &Sesiuni, server: &str, referinta: &str) -> bool {
        let Some(s) = sesiuni.incarca(server, referinta).ok().flatten() else {
            return false;
        };
        let Some((a, b)) = texte(&s) else {
            tracing::warn!(target: "gmotion::app", "sesiunea offline nu mai are textele ei");
            return false;
        };
        let cheie = (server.to_string(), referinta.to_string());
        self.arata_diferente = self.comparate.contains(&cheie);
        self.nume = s.eticheta().to_string();
        self.nume_auto = s
            .date
            .get(CHEIE)
            .and_then(|d| d.get("nume"))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        self.texte = (a.clone(), b.clone());
        self.de_pus = Some((a, b));
        self.eroare = String::new();
        self.cheie = Some(cheie);
        if self.arata_diferente {
            self.porneste_calculul();
        }
        true
    }

    /// O sesiune a fost stearsa sau redenumita din bara: perechea de acum
    /// isi ia numele din nou, sau ramane fara sesiune.
    pub fn sesiune_schimbata(&mut self, sesiuni: &Sesiuni) {
        let Some((server, referinta)) = self.cheie.clone() else {
            return;
        };
        match sesiuni.incarca(&server, &referinta).ok().flatten() {
            Some(s) => self.nume = s.eticheta().to_string(),
            None => {
                self.comparate.remove(&(server, referinta));
                self.cheie = None;
            }
        }
    }

    /// Diferentele textelor de acum, daca s-au calculat.
    pub fn diferente(&self) -> Option<&Diferente> {
        self.gata.as_ref().filter(|d| d.generatie == self.generatie)
    }

    /// Calculul diferentelor inca ruleaza.
    pub fn se_calculeaza(&self) -> bool {
        self.calcul.is_some()
    }

    /// Pe ceasul ferestrei: a sosit calculul? `true` = se redeseneaza.
    pub fn verifica_calculul(&mut self) -> bool {
        let Some((g, rx)) = &self.calcul else {
            return false;
        };
        match rx.try_recv() {
            Ok(d) => {
                let g = *g;
                self.calcul = None;
                if d.generatie == g && g == self.generatie {
                    self.gata = Some(d);
                    return true;
                }
                false
            }
            Err(mpsc::TryRecvError::Empty) => false,
            Err(mpsc::TryRecvError::Disconnected) => {
                // firul a cazut: nu ramanem cu „se calculeaza" pe ecran
                tracing::warn!(target: "gmotion::app", "calculul diferentelor offline s-a oprit");
                self.calcul = None;
                true
            }
        }
    }

    /// Diferentele se calculeaza pe alt fir: modelul editorului e acelasi
    /// motor ca in editor (un singur motor), doar ca nu pe firul ferestrei.
    /// Un calcul vechi care inca ruleaza se lasa sa termine; rezultatul lui
    /// se arunca.
    fn porneste_calculul(&mut self) {
        // aceleasi texte, deja calculate sau pe drum: nimic de pornit
        let la_zi = self.texte_calculate == self.texte
            && (self.calcul.is_some()
                || self
                    .gata
                    .as_ref()
                    .is_some_and(|d| d.generatie == self.generatie));
        if la_zi {
            return;
        }
        self.generatie += 1;
        let g = self.generatie;
        let (a, b) = self.texte.clone();
        self.texte_calculate = self.texte.clone();
        let (tx, rx) = mpsc::channel();
        let pornit = std::thread::Builder::new()
            .name("gmotion-offline".into())
            .spawn(move || {
                let t = std::time::Instant::now();
                let model = model_editor::construieste(&a, &b);
                let rezumat = model_editor::rezumat_linii(&a, &b);
                tracing::info!(
                    target: "gmotion::app",
                    ms = t.elapsed().as_millis() as u64,
                    randuri = model.randuri.len(),
                    "diferente offline calculate"
                );
                let _ = tx.send(Diferente {
                    generatie: g,
                    model,
                    rezumat,
                });
            });
        match pornit {
            Ok(_) => self.calcul = Some((g, rx)),
            Err(e) => {
                tracing::warn!(target: "gmotion::app", eroare = %e, "nu pot porni calculul offline");
                self.calcul = None;
            }
        }
    }

    fn refuza(&mut self, mesaj: &str) -> String {
        self.eroare = mesaj.to_string();
        mesaj.to_string()
    }
}

/// Cele doua texte ale unei sesiuni offline.
pub fn texte(s: &Sesiune) -> Option<(String, String)> {
    let d = s.date.get(CHEIE)?;
    let text = |c: &str| d.get(c).and_then(|v| v.as_str()).map(str::to_string);
    Some((text("sursa")?, text("tinta")?))
}

/// Sesiunile offline de pe disc, cele mai noi primele.
fn sesiuni_offline(sesiuni: &Sesiuni) -> Vec<Sesiune> {
    let mut v: Vec<Sesiune> = sesiuni
        .lista()
        .unwrap_or_default()
        .into_iter()
        .filter(|s| s.auth == crate::stare::AUTH_OFFLINE)
        .collect();
    // `salvata` are minute; doua comparari in acelasi minut se ordoneaza
    // dupa `ordine` (nanosecunde)
    v.sort_by_key(|s| std::cmp::Reverse((s.salvata.clone(), ordine(s))));
    v
}

/// Peste [`MAX_SESIUNI`], cele mai vechi se sterg. Cea de acum nu, chiar
/// daca ceasul ar spune altfel.
fn curata(sesiuni: &Sesiuni, pastrata: &(String, String)) {
    let toate = sesiuni_offline(sesiuni);
    let mut tinute = 0;
    for s in &toate {
        let e_pastrata = s.server == pastrata.0 && s.referinta == pastrata.1;
        if e_pastrata || tinute < MAX_SESIUNI - 1 {
            tinute += usize::from(!e_pastrata);
            continue;
        }
        match sesiuni.sterge(&s.server, &s.referinta) {
            Ok(_) => tracing::info!(
                target: "gmotion::app",
                referinta = %s.referinta,
                "sesiune offline veche stearsa (peste {MAX_SESIUNI})"
            ),
            Err(e) => {
                tracing::warn!(target: "gmotion::app", eroare = %e, "nu pot sterge sesiunea offline")
            }
        }
    }
}

fn ordine(s: &Sesiune) -> u64 {
    s.date
        .get(CHEIE)
        .and_then(|d| d.get("ordine"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}

fn ordine_acum() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// Inceputul unui text, pana la 64 KB: antetul `CREATE` e sus, iar pe 2 MB
/// lexerul ar costa degeaba pe firul ferestrei.
fn inceput(t: &str) -> &str {
    let mut n = t.len().min(64 * 1024);
    while !t.is_char_boundary(n) {
        n -= 1;
    }
    &t[..n]
}

/// O referinta care nu exista inca: cheia fisierului, nu se vede in bara.
fn referinta_noua(existente: &[&Recenta]) -> String {
    let baza = format!("offline-{}", ordine_acum());
    let mut r = baza.clone();
    let mut k = 1;
    while existente.iter().any(|s| s.sursa == r) {
        k += 1;
        r = format!("{baza}-{k}");
    }
    r
}

/// Urmatorul N din „Sesiune N": unul peste cel mai mare folosit, ca un
/// numar sa nu revina cat sesiunea lui inca exista.
fn numar_nou(existente: &[&Recenta]) -> u32 {
    existente
        .iter()
        .filter_map(|s| {
            s.nume
                .strip_prefix("Sesiune ")
                .or_else(|| s.nume.strip_prefix("Session "))
                .and_then(|n| n.trim().parse::<u32>().ok())
        })
        .max()
        .unwrap_or(0)
        + 1
}

#[cfg(test)]
mod teste {
    use super::*;

    /// Compara cum o face aplicatia: cu lista din bara de acum, apoi
    /// asteapta scrierea (testul citeste discul imediat).
    fn compara(o: &mut Offline, s: &Sesiuni, a: &str, b: &str) -> Result<(), String> {
        let r = o.compara(
            s,
            &crate::stare::recente(s, Limba::Romana),
            a,
            b,
            Limba::Romana,
        );
        o.termina_scrierile();
        r
    }

    fn sesiuni(eticheta: &str) -> (Sesiuni, std::path::PathBuf) {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!(
            "gmotion-offline-{eticheta}-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let s = Sesiuni::in_director(modul::NUME, d.join("sesiuni")).expect("sesiunile");
        (s, d)
    }

    /// Compara pe un text schimbat scrie in aceeasi sesiune: pana la etapa
    /// 45 fiecare text facea alta sesiune („ai doua sesiuni si nu intelegi
    /// nimic").
    #[test]
    fn textul_schimbat_ramane_in_aceeasi_sesiune() {
        let (s, d) = sesiuni("aceeasi");
        let mut o = Offline::noua();
        compara(&mut o, &s, "SELECT 1", "SELECT 2").expect("compara");
        let cheie = o.cheie.clone().expect("sesiune");
        assert!(o.arata_diferente);
        o.editeaza();
        assert!(!o.arata_diferente);
        compara(&mut o, &s, "SELECT 1", "SELECT 3").expect("compara");
        assert_eq!(o.cheie.as_ref(), Some(&cheie));
        assert_eq!(sesiuni_offline(&s).len(), 1);
        assert_eq!(o.texte.1, "SELECT 3");

        o.pereche_noua();
        assert!(o.cheie.is_none());
        assert_eq!(o.de_pus, Some((String::new(), String::new())));
        compara(&mut o, &s, "SELECT 1", "SELECT 4").expect("compara");
        assert_eq!(sesiuni_offline(&s).len(), 2);
        let _ = std::fs::remove_dir_all(d);
    }

    /// Numele: obiectul din cod, altfel „Sesiune N", crescator; un nume
    /// dat de om nu se rescrie la urmatorul Compara.
    #[test]
    fn numele_vine_din_cod_altfel_sesiune_n() {
        let (s, d) = sesiuni("nume");
        let mut o = Offline::noua();
        compara(&mut o, &s, "SELECT 1", "SELECT 2").expect("compara");
        assert_eq!(o.nume, "Sesiune 1");
        o.pereche_noua();
        compara(&mut o, &s, "SELECT 1", "SELECT 2").expect("compara");
        assert_eq!(o.nume, "Sesiune 2");
        o.pereche_noua();
        compara(
            &mut o,
            &s,
            "CREATE PROC dbo.uspA AS SELECT 1",
            "ALTER PROC dbo.uspA AS SELECT 2",
        )
        .expect("compara");
        assert_eq!(o.nume, "dbo.uspA");
        let (server, referinta) = o.cheie.clone().expect("sesiune");
        s.redenumeste(&server, &referinta, "a mea")
            .expect("redenumita");
        o.sesiune_schimbata(&s);
        assert_eq!(o.nume, "a mea");
        compara(&mut o, &s, "CREATE PROC dbo.uspB AS SELECT 1", "SELECT 3").expect("compara");
        assert_eq!(o.nume, "a mea", "numele dat de om ramane");
        let _ = std::fs::remove_dir_all(d);
    }

    /// Cel mult [`MAX_SESIUNI`]: a 11-a o sterge pe cea mai veche, nu pe cea
    /// de acum; un text peste [`MAX_OCTETI`] se refuza fara sa scrie nimic.
    #[test]
    fn limitele_tin_sub_incarcare() {
        let (s, d) = sesiuni("limite");
        let mut o = Offline::noua();
        let mut prima = None;
        for i in 0..(MAX_SESIUNI + 3) {
            o.pereche_noua();
            compara(&mut o, &s, "SELECT 1", &format!("SELECT {i}")).expect("compara");
            prima.get_or_insert(o.cheie.clone());
        }
        let ramase = sesiuni_offline(&s);
        assert_eq!(ramase.len(), MAX_SESIUNI);
        let prima = prima.flatten().expect("prima");
        assert!(
            !ramase.iter().any(|x| x.referinta == prima.1),
            "cea mai veche a plecat"
        );
        assert!(ramase
            .iter()
            .any(|x| Some((x.server.clone(), x.referinta.clone())) == o.cheie));

        let mare = "x".repeat(MAX_OCTETI + 1);
        o.pereche_noua();
        let e = compara(&mut o, &s, &mare, "SELECT 1").expect_err("prea mare");
        assert!(e.contains("2 MB"), "{e}");
        assert_eq!(o.eroare, e);
        assert!(o.cheie.is_none());
        assert_eq!(sesiuni_offline(&s).len(), MAX_SESIUNI);
        assert!(compara(&mut o, &s, " ", "SELECT 1").is_err());
        let _ = std::fs::remove_dir_all(d);
    }

    /// Redeschiderea: comparata in rularea asta, pe diferente; altfel (ca
    /// dupa o repornire) cu textele in panouri.
    #[test]
    fn redeschiderea_arata_diferentele_doar_daca_s_au_comparat_acum() {
        let (s, d) = sesiuni("redeschidere");
        let mut o = Offline::noua();
        compara(&mut o, &s, "SELECT 1", "SELECT 2").expect("compara");
        let (server, referinta) = o.cheie.clone().expect("sesiune");
        o.pereche_noua();
        assert!(o.deschide(&s, &server, &referinta));
        assert!(o.arata_diferente);
        assert_eq!(o.de_pus, Some(("SELECT 1".into(), "SELECT 2".into())));

        // alta rulare a aplicatiei: aceeasi sesiune, dar necomparata acum
        let mut dupa = Offline::noua();
        assert!(dupa.deschide(&s, &server, &referinta));
        assert!(!dupa.arata_diferente);
        assert_eq!(dupa.texte.1, "SELECT 2");

        s.sterge(&server, &referinta).expect("stearsa");
        dupa.sesiune_schimbata(&s);
        assert!(dupa.cheie.is_none());
        assert!(!dupa.deschide(&s, &server, &referinta));
        let _ = std::fs::remove_dir_all(d);
    }
}
