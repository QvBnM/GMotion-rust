//! Marca din capul barii laterale: nucleul viu si sfera noua (`fereastra::marca`).
//!
//! **Se strica astfel:** ceasul nucleului ramane pornit cand mouse-ul a plecat
//! de pe dala, si aplicatia redeseneaza la fiecare cadru pe orice ecran (pe
//! RDP, fara placa video, se simte); sau nucleul sare la alta poza cand
//! incepe sau se opreste miscarea. In repaus marca e o imagine fixa: se
//! reface doar cand se schimba starea conexiunilor.

use std::cell::Cell;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use gmotion_fereastra::marca::{nucleu, sfera_noua, Poza, T_REPAUS};
use slint::Image;

/// Marimea imaginilor in pixeli logici: nucleul ocupa 38 px pe dala, sfera
/// 26. Se deseneaza la marimea fizica exacta (dupa scara ferestrei), nu mai
/// mari: micsorate de Slint, liniile subtiri ies granulate.
pub const LATURA_NUCLEU: f32 = 38.0;
pub const LATURA_SFERA: f32 = 26.0;

/// Cat de des se misca nucleul sub mouse: ~30 de cadre pe secunda ajung la
/// o imagine de 114 px (un cadru tine sub o milisecunda).
const PAS_CEAS: Duration = Duration::from_millis(33);

type Pune = Box<dyn Fn(Image)>;

/// Nucleul si sfera din bara, cu miscarea lor. Imaginile ajung in fereastra
/// prin cele doua functii date la facere.
pub struct MarcaBara {
    /// timpul miscarii la care s-a oprit nucleul ultima data; urmatorul hover
    /// continua de aici, deci nu sare
    t: Cell<f32>,
    conexiuni: Cell<(bool, bool)>,
    /// scara ferestrei (pixeli fizici pe pixel logic)
    scara: Cell<f32>,
    /// cand a inceput hover-ul de acum, si de la ce `t`
    pornit: Cell<Option<(Instant, f32)>>,
    ceas: slint::Timer,
    pune_nucleu: Pune,
    pune_sfera: Pune,
}

impl MarcaBara {
    /// Face marca in repaus si o pune o data in fereastra.
    pub fn noua(
        pune_nucleu: impl Fn(Image) + 'static,
        pune_sfera: impl Fn(Image) + 'static,
    ) -> Rc<Self> {
        let m = Rc::new(MarcaBara {
            t: Cell::new(T_REPAUS),
            conexiuni: Cell::new((true, true)),
            scara: Cell::new(1.0),
            pornit: Cell::new(None),
            ceas: slint::Timer::default(),
            pune_nucleu: Box::new(pune_nucleu),
            pune_sfera: Box::new(pune_sfera),
        });
        m.deseneaza();
        m
    }

    /// Starea celor doua conexiuni: jumatatea neconectata a nucleului isi
    /// pierde culoarea. Nu redeseneaza daca nu s-a schimbat nimic.
    pub fn conexiuni(&self, before: bool, after: bool) {
        if self.conexiuni.replace((before, after)) != (before, after) {
            self.deseneaza();
        }
    }

    /// Scara ferestrei: imaginile se refac la marimea fizica noua, doar daca
    /// s-a schimbat (mutare pe un monitor cu alta marire).
    pub fn scara(&self, s: f32) {
        let s = if s.is_finite() && s > 0.0 { s } else { 1.0 };
        if self.scara.replace(s) != s {
            self.deseneaza();
        }
    }

    /// Mouse-ul a intrat pe dala (`true`) sau a iesit. Cat e pe ea, nucleul se
    /// misca; cand iese, ramane in poza la care a ajuns si ceasul se opreste.
    pub fn hover(self: &Rc<Self>, pe: bool) {
        if pe {
            if self.ceas.running() {
                return;
            }
            self.pornit.set(Some((Instant::now(), self.t.get())));
            let slab: Weak<Self> = Rc::downgrade(self);
            self.ceas
                .start(slint::TimerMode::Repeated, PAS_CEAS, move || {
                    if let Some(m) = slab.upgrade() {
                        m.bataie();
                    }
                });
        } else {
            self.bataie();
            self.ceas.stop();
            self.pornit.set(None);
        }
    }

    /// Ceasul nucleului merge (deci aplicatia redeseneaza). Doar cat e
    /// mouse-ul pe dala.
    pub fn se_misca(&self) -> bool {
        self.ceas.running()
    }

    /// Timpul miscarii la care e nucleul acum.
    pub fn timp(&self) -> f32 {
        self.t.get()
    }

    fn bataie(&self) {
        if let Some((cand, de_la)) = self.pornit.get() {
            self.t.set(de_la + cand.elapsed().as_secs_f32());
            self.deseneaza();
        }
    }

    fn deseneaza(&self) {
        let (b, a) = self.conexiuni.get();
        let (t, s) = (self.t.get(), self.scara.get());
        let px = |l: f32| (l * s).round() as u32;
        (self.pune_nucleu)(nucleu(px(LATURA_NUCLEU), Poza::la(t), b, a));
        // sfera se intoarce incet odata cu nucleul; in repaus sta
        (self.pune_sfera)(sfera_noua(px(LATURA_SFERA), (t - T_REPAUS) * 0.22));
    }

    /// Doar pentru teste: o bataie de ceas, fara sa astepti dupa el.
    #[cfg(test)]
    fn bate(&self) {
        self.bataie();
    }
}

#[cfg(test)]
mod teste {
    use super::*;
    use std::cell::RefCell;

    fn marca() -> (Rc<MarcaBara>, Rc<RefCell<usize>>) {
        let puse = Rc::new(RefCell::new(0usize));
        let p = puse.clone();
        let m = MarcaBara::noua(move |_| *p.borrow_mut() += 1, |_| {});
        (m, puse)
    }

    #[test]
    fn in_repaus_nu_se_misca_nimic() {
        let (m, puse) = marca();
        // imaginea de repaus se pune o data, la facere
        assert_eq!(*puse.borrow(), 1);
        assert!(!m.se_misca());
        // aceeasi stare a conexiunilor nu redeseneaza
        m.conexiuni(true, true);
        assert_eq!(*puse.borrow(), 1);
        m.conexiuni(true, false);
        assert_eq!(*puse.borrow(), 2);
        // scara: aceeasi nu redeseneaza, alta da (alt monitor)
        m.scara(1.0);
        assert_eq!(*puse.borrow(), 2);
        m.scara(1.5);
        assert_eq!(*puse.borrow(), 3);
        assert!(!m.se_misca());
    }

    #[test]
    fn hover_porneste_ceasul_si_iesirea_il_opreste() {
        let (m, puse) = marca();
        m.hover(true);
        assert!(m.se_misca(), "sub mouse nucleul trebuie sa se miste");
        // al doilea „a intrat" nu porneste alt ceas
        m.hover(true);
        std::thread::sleep(Duration::from_millis(5));
        m.bate();
        assert!(m.timp() > T_REPAUS, "timpul miscarii n-a inaintat");
        m.hover(false);
        assert!(!m.se_misca(), "ceasul a ramas pornit dupa iesire");
        let dupa = *puse.borrow();
        let t = m.timp();
        // fara mouse, o bataie ratacita nu mai deseneaza si nu muta poza
        m.bate();
        assert_eq!(*puse.borrow(), dupa);
        assert_eq!(m.timp(), t);
        // urmatorul hover continua din poza la care s-a oprit, nu sare
        m.hover(true);
        m.bate();
        assert!(m.timp() >= t);
        m.hover(false);
    }
}
