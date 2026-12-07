//! Jetoanele temei, in doua palete cu aceleasi nume: `INTUNECAT` si
//! `LUMINOS` (`cercetare/schita-slint/`, decizia din 2026-11-18 in
//! `JURNAL.md`). De aici se umple globalul `Tema` din Slint si de aici se
//! verifica contrastul, pe amandoua.
//!
//! **Se strica astfel:** o culoare scrisa de mana in `.slint` divergeaza de
//! paleta (si nimic nu o mai verifica), un text ajunge pe un fundal pe care nu
//! se citeste, sau o paleta primeste un jeton pe care cealalta nu-l are.
//! De-aia culorile nu stau in `.slint`, iar `Paleta` e o singura structura.

/// O culoare opaca, `0xRRGGBB`.
pub type Culoare = u32;

/// O culoare cu transparenta, `0xAARRGGBB`: umbrele si voalurile. Stau in
/// paleta din acelasi motiv ca restul — scrise de mana in `.slint`, nu le
/// mai verifica nimeni si diferenta dintre teme se pierde.
pub type CuloareA = u32;

/// Modul ferestrei. Acelasi set de jetoane, alte valori.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mod {
    /// Implicit: stilul hartii, ales primul de Mihai. Butonul de tema il
    /// schimba, iar alegerea se tine minte in configurare.
    #[default]
    Intunecat,
    Luminos,
}

impl Mod {
    pub fn paleta(self) -> &'static Paleta {
        match self {
            Mod::Intunecat => &INTUNECAT,
            Mod::Luminos => &LUMINOS,
        }
    }

    /// `intunecat` / `luminos`, ca la `gmotion-ui --tema`.
    pub fn din_nume(nume: &str) -> Option<Mod> {
        match nume.trim().to_lowercase().as_str() {
            "intunecat" | "întunecat" | "dark" => Some(Mod::Intunecat), // diacritice-permise: date de test
            "luminos" | "light" => Some(Mod::Luminos),
            _ => None,
        }
    }

    pub fn nume(self) -> &'static str {
        match self {
            Mod::Intunecat => "intunecat",
            Mod::Luminos => "luminos",
        }
    }
}

/// Toate culorile unei palete. Starile: `mod_*` modificat, `add_*` doar in
/// sursa (se aduce in baza), `del_*` doar in baza; `*_text` text si numere
/// de linie, `*_fundal` randul, `*_bara` jgheabul si patratul de pe harta,
/// `*_inlinie` caracterele schimbate. `s_*` sintaxa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paleta {
    /// fereastra
    pub fundal: Culoare,
    /// antete, carduri, panouri
    pub suprafata: Culoare,
    /// un nivel deasupra suprafetei: rand peste care treci, buton secundar
    pub strat: Culoare,
    /// butonul / randul **apasat**, o treapta peste `strat`. Pana pe
    /// 2026-12-07 apasarea folosea `mod_fundal` (chihlimbarul starii
    /// „modificat"): pe fundal luminos iesea un galben care nu insemna nimic.
    pub apasat: Culoare,
    /// inelul de focus (Tab, camp activ): se vede pe orice fundal al temei
    pub contur_focus: Culoare,
    /// fundul zonelor „sapate" in material (`Sapat.adanc` din `.slint`)
    pub sapat_adanc: Culoare,
    /// muchia fina a zonei sapate (`Sapat.muchie`)
    pub sapat_muchie: Culoare,
    /// zona de cod; panoul Baza din editor
    pub cod_fundal: Culoare,
    /// panoul Sursa din editor (doar citire)
    pub panou_sursa: Culoare,
    /// capul panoului Sursa
    pub cap_sursa: Culoare,
    /// capul panoului Baza (editabil)
    pub cap_baza: Culoare,
    /// conturul panoului Baza
    pub contur_baza: Culoare,
    /// separatoare, contururi
    pub linie: Culoare,
    /// intre randuri
    pub linie_slaba: Culoare,
    /// textul principal
    pub text: Culoare,
    /// etichete, contoare
    pub text_secundar: Culoare,
    /// numere de linie, schema, indicii
    pub text_tert: Culoare,
    /// randul selectat, plin
    pub selectie: Culoare,
    /// textul pe randul selectat
    pub pe_selectie: Culoare,
    /// actiunea principala (chihlimbar)
    pub accent: Culoare,
    /// textul pe accent
    pub pe_accent: Culoare,
    /// text in culoarea accentului (link, „referinta")
    pub accent_text: Culoare,
    /// ce ai scris tu, „editabil"
    pub tine: Culoare,
    /// textul pe eticheta „editabil"
    pub pe_tine: Culoare,
    pub mod_text: Culoare,
    pub mod_fundal: Culoare,
    pub mod_bara: Culoare,
    pub mod_inlinie: Culoare,
    pub add_text: Culoare,
    pub add_fundal: Culoare,
    pub add_bara: Culoare,
    pub add_inlinie: Culoare,
    pub del_text: Culoare,
    pub del_fundal: Culoare,
    pub del_bara: Culoare,
    pub del_inlinie: Culoare,
    /// obiect care difera doar in setari SET (patratul de pe harta)
    pub set_bara: Culoare,
    /// patrat / bara pentru „identic"
    pub ident: Culoare,
    /// Rolul Before: starea de dinainte. Chihlimbar, ca emisfera de sus
    /// a sferei din marca; Before e punctul de plecare al comparari.
    pub before: Culoare,
    /// Rolul After: starea de dupa. Turcoaz, ca emisfera de jos.
    pub after: Culoare,
    /// becul verde: conectat, pas trecut
    pub ok: Culoare,
    /// harta din lista: patratele si bara de proportie (modificat, doar in
    /// sursa, doar in baza, identic). Mai stinse decat `*_bara` din editor,
    /// ca sute de patrate alaturi sa nu orbeasca.
    pub harta_mod: Culoare,
    pub harta_add: Culoare,
    pub harta_del: Culoare,
    pub harta_gol: Culoare,
    /// hasura de pe partea fara linii, dunga 1
    pub hasura_a: Culoare,
    /// hasura, dunga 2
    pub hasura_b: Culoare,
    pub s_cuvant: Culoare,
    pub s_sir: Culoare,
    pub s_numar: Culoare,
    pub s_variabila: Culoare,
    pub s_comentariu: Culoare,
    /// umbra scurta: un card ridicat de pe panza, zona sapata
    pub umbra_mica: CuloareA,
    /// umbra unui panou care pluteste (sertar, meniu deschis)
    pub umbra_mare: CuloareA,
    /// voalul peste ecran, cat un panou e deschis peste el
    pub voal: CuloareA,
    /// fundalul pastilei de cadre (`--fps`), peste orice ecran
    pub fundal_monitor: CuloareA,
    /// banda unei linii de eroare din jurnal
    pub banda_eroare: CuloareA,
    /// banda unei linii de atentie din jurnal
    pub banda_atentie: CuloareA,
    /// butonul de inchidere a ferestrei, sub cursor
    pub inchidere: Culoare,
    /// acelasi buton, apasat
    pub inchidere_apasat: Culoare,
    /// crucea de pe butonul de inchidere aprins
    pub pe_inchidere: Culoare,
    /// cadrele sub prag, in monitorul de cadre
    pub cadre_bune: Culoare,
    /// cadrele peste prag
    pub cadre_lente: Culoare,
    /// fundalul deschis de sub sigla Slint din „Despre": `AboutSlint` are
    /// culorile lui, gandite pe fond deschis
    pub pat_sigla: Culoare,
}

/// Fondul bleumarin al hartii; starile in culori vii.
/// Culorile ecranelor spatiale (pornire, meniu, „in curand"). **Nu depind
/// de tema**: acolo fundalul e cerul, o imagine intunecata, iar un text pe
/// paleta luminoasa ar fi ilizibil pe el. Decizia e in `JURNAL.md`,
/// 2026-11-28: comutatorul de tema isi pastreaza efectul de la conectare
/// incolo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spatiu {
    pub text: Culoare,
    pub text_secundar: Culoare,
    pub text_tert: Culoare,
    /// randul din meniu: in repaus, sub mouse, ales
    pub rand: Culoare,
    pub rand_hover: Culoare,
    pub rand_ales: Culoare,
    pub linie: Culoare,
    pub accent: Culoare,
    pub pe_accent: Culoare,
}

pub const SPATIU: Spatiu = Spatiu {
    text: 0xeef1ff,
    text_secundar: 0xa3acd0,
    text_tert: 0x7d87ab,
    rand: 0x0d1324,
    rand_hover: 0x16203c,
    rand_ales: 0x1b2440,
    linie: 0x2a3658,
    accent: 0xfbbf24,
    pe_accent: 0x1a1200,
};

pub const INTUNECAT: Paleta = Paleta {
    fundal: 0x0d1120,
    suprafata: 0x151a2e,
    strat: 0x1d2440,
    apasat: 0x222a4a,
    contur_focus: 0xffb547,
    sapat_adanc: 0x0e1222,
    sapat_muchie: 0x070a14,
    cod_fundal: 0x0f1424,
    panou_sursa: 0x131930,
    cap_sursa: 0x1a2038,
    cap_baza: 0x221d3d,
    contur_baza: 0x4b3a78,
    linie: 0x2a3255,
    linie_slaba: 0x1e2542,
    text: 0xeef1ff,
    text_secundar: 0xa3acd0,
    text_tert: 0x8a93b8,
    selectie: 0x3a4680,
    pe_selectie: 0xffffff,
    accent: 0xffb547,
    pe_accent: 0x1a1200,
    accent_text: 0xffb547,
    tine: 0xb98cff,
    pe_tine: 0x140a26,
    mod_text: 0xffb547,
    mod_fundal: 0x312b29,
    mod_bara: 0xffb547,
    mod_inlinie: 0x44372c,
    add_text: 0x3ddc97,
    add_fundal: 0x152e33,
    add_bara: 0x3ddc97,
    add_inlinie: 0x183c3b,
    del_text: 0xff6b81,
    del_fundal: 0x2e1f30,
    del_bara: 0xff6b81,
    del_inlinie: 0x49293a,
    set_bara: 0x8f9bff,
    ident: 0x232a45,
    before: 0xfbbf24,
    after: 0x22d3ee,
    ok: 0x3ddc97,
    harta_mod: 0xe9a23b,
    harta_add: 0x1fa971,
    harta_del: 0xe4485d,
    harta_gol: 0x2a3146,
    hasura_a: 0x0f1424,
    hasura_b: 0x1a2038,
    s_cuvant: 0x8fb4ff,
    s_sir: 0xffcf8a,
    s_numar: 0xffcf8a,
    s_variabila: 0xd6a8ff,
    s_comentariu: 0x8a93b8,
    umbra_mica: 0x80000000,
    umbra_mare: 0x8c000000,
    voal: 0x99000000,
    fundal_monitor: 0xc0000000,
    banda_eroare: 0x16ff6b6b,
    banda_atentie: 0x16ffb547,
    inchidere: 0xc62828,
    inchidere_apasat: 0xa01b24,
    pe_inchidere: 0xffffff,
    cadre_bune: 0x7cfc9a,
    cadre_lente: 0xffb347,
    pat_sigla: 0xf4f5f7,
};

/// Paleta modului luminos. **Nu e inversul celei intunecate** (Mihai,
/// 2026-12-07: „pe Light nu arata foarte bine, trebuie facuta o paleta
/// diferita"): pe fundal deschis ochiul separa suprafetele mult mai greu
/// decat pe unul inchis, deci treptele sunt mai departate decat ar sugera
/// simetria cu modul intunecat.
///
/// Regulile paletei:
/// - trei trepte de suprafata care se vad una langa alta: panza `fundal`
///   (cenusiu-albastru), cardurile `suprafata` (alb) si `strat` (treapta de
///   hover / buton secundar). Inainte erau `f4f5f8` / `ffffff` / `eceef3`,
///   adica sub 4% luminanta diferenta intre ele: cardurile pluteau pe nimic
///   si hover-ul nu se vedea.
/// - contururi vizibile: `linie` e un cenusiu adevarat, nu o umbra de alb.
/// - `apasat` e o treapta sub `strat`, nu chihlimbarul starii „modificat".
/// - textul: trei trepte distincte (`text`, `text_secundar`, `text_tert`),
///   toate peste 4,5:1 pe `fundal`, `suprafata` si `strat` (testul de
///   contrast le verifica).
pub const LUMINOS: Paleta = Paleta {
    fundal: 0xe8ebf2,
    suprafata: 0xffffff,
    strat: 0xdde3ee,
    apasat: 0xccd5e5,
    contur_focus: 0x8a5300,
    sapat_adanc: 0xf4f7fc,
    sapat_muchie: 0xc9d1e0,
    cod_fundal: 0xffffff,
    panou_sursa: 0xf4f6fb,
    cap_sursa: 0xe4e9f3,
    cap_baza: 0xf1e8fd,
    contur_baza: 0xa779e2,
    linie: 0xc3cbdb,
    linie_slaba: 0xdee4ee,
    text: 0x0e1118,
    text_secundar: 0x3f4859,
    text_tert: 0x51596c,
    selectie: 0x24365f,
    pe_selectie: 0xffffff,
    accent: 0xf0a01a,
    pe_accent: 0x1a1200,
    accent_text: 0x87540a,
    tine: 0x6d20bd,
    pe_tine: 0xffffff,
    mod_text: 0x87540a,
    mod_fundal: 0xfdefd4,
    mod_bara: 0xef9d0b,
    mod_inlinie: 0xf7cf90,
    add_text: 0x0a5e30,
    add_fundal: 0xd6f5e3,
    add_bara: 0x12b85c,
    add_inlinie: 0x96e2b8,
    del_text: 0xb30c43,
    del_fundal: 0xfddfe9,
    del_bara: 0xe6115a,
    del_inlinie: 0xfac3d6,
    set_bara: 0x4f53cf,
    ident: 0xd3dae7,
    before: 0xa14708,
    after: 0x0a6781,
    ok: 0x046c4e,
    harta_mod: 0xdf8f12,
    harta_add: 0x119962,
    harta_del: 0xd93650,
    harta_gol: 0xd7dde9,
    hasura_a: 0xffffff,
    hasura_b: 0xeaeef6,
    s_cuvant: 0x6d20bd,
    s_sir: 0x9c3207,
    s_numar: 0x9c3207,
    s_variabila: 0x0053b8,
    s_comentariu: 0x51596c,
    umbra_mica: 0x260f1115,
    umbra_mare: 0x400f1115,
    voal: 0x660f1115,
    fundal_monitor: 0xc0000000,
    banda_eroare: 0x10d32f2f,
    banda_atentie: 0x10b27400,
    inchidere: 0xd32f2f,
    inchidere_apasat: 0xa01b24,
    pe_inchidere: 0xffffff,
    cadre_bune: 0x1f7a3f,
    cadre_lente: 0xb27400,
    pat_sigla: 0xf4f5f7,
}; // --- tipografie: Geist si Geist Mono (SIL OFL 1.1, `fonturi/LICENSE-OFL-1.1-Geist.txt`)
pub const FONT_UI: &str = "Geist";
pub const FONT_MONO: &str = "Geist Mono";

/// Luminanta relativa WCAG a unei culori.
fn luminanta(c: Culoare) -> f64 {
    let canal = |v: u32| {
        let x = v as f64 / 255.0;
        if x <= 0.03928 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * canal((c >> 16) & 0xff) + 0.7152 * canal((c >> 8) & 0xff) + 0.0722 * canal(c & 0xff)
}

/// Raportul de contrast WCAG 2.1 intre doua culori opace (1,0 .. 21,0).
pub fn contrast(a: Culoare, b: Culoare) -> f64 {
    let (la, lb) = (luminanta(a), luminanta(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[cfg(test)]
mod teste {
    use super::*;

    /// Minimul WCAG AA pentru text normal.
    const AA: f64 = 4.5;

    type Jeton = fn(&Paleta) -> Culoare;

    /// Fiecare pereche text / fundal pe care o deseneaza ecranele, in ambele
    /// moduri. Daca adaugi o culoare de text, adauga-i si perechile aici.
    const PERECHI: &[(&str, Jeton, Jeton)] = &[
        ("text pe fundal", |p| p.text, |p| p.fundal),
        ("text pe suprafata", |p| p.text, |p| p.suprafata),
        ("text pe strat", |p| p.text, |p| p.strat),
        ("text pe apasat", |p| p.text, |p| p.apasat),
        ("text pe cod", |p| p.text, |p| p.cod_fundal),
        ("text pe panoul sursa", |p| p.text, |p| p.panou_sursa),
        ("text pe capul sursei", |p| p.text, |p| p.cap_sursa),
        ("text pe capul bazei", |p| p.text, |p| p.cap_baza),
        ("text pe bloc modificat", |p| p.text, |p| p.mod_fundal),
        ("text pe bloc adaugat", |p| p.text, |p| p.add_fundal),
        ("text pe bloc sters", |p| p.text, |p| p.del_fundal),
        ("text pe in-linie modificat", |p| p.text, |p| p.mod_inlinie),
        ("text pe in-linie adaugat", |p| p.text, |p| p.add_inlinie),
        ("text pe in-linie sters", |p| p.text, |p| p.del_inlinie),
        ("secundar pe fundal", |p| p.text_secundar, |p| p.fundal),
        (
            "secundar pe suprafata",
            |p| p.text_secundar,
            |p| p.suprafata,
        ),
        ("secundar pe strat", |p| p.text_secundar, |p| p.strat),
        ("secundar pe apasat", |p| p.text_secundar, |p| p.apasat),
        ("secundar pe cod", |p| p.text_secundar, |p| p.cod_fundal),
        (
            "secundar pe panoul sursa",
            |p| p.text_secundar,
            |p| p.panou_sursa,
        ),
        (
            "secundar pe capul sursei",
            |p| p.text_secundar,
            |p| p.cap_sursa,
        ),
        (
            "secundar pe capul bazei",
            |p| p.text_secundar,
            |p| p.cap_baza,
        ),
        ("tert pe fundal", |p| p.text_tert, |p| p.fundal),
        ("tert pe suprafata", |p| p.text_tert, |p| p.suprafata),
        ("tert pe strat", |p| p.text_tert, |p| p.strat),
        ("tert pe apasat", |p| p.text_tert, |p| p.apasat),
        ("tert pe cod", |p| p.text_tert, |p| p.cod_fundal),
        ("tert pe panoul sursa", |p| p.text_tert, |p| p.panou_sursa),
        // in interiorul unui bloc diferit, numarul de linie ia culoarea blocului
        (
            "numar de linie in bloc modificat",
            |p| p.mod_text,
            |p| p.mod_fundal,
        ),
        (
            "numar de linie in bloc adaugat",
            |p| p.add_text,
            |p| p.add_fundal,
        ),
        (
            "numar de linie in bloc sters",
            |p| p.del_text,
            |p| p.del_fundal,
        ),
        ("modificat pe suprafata", |p| p.mod_text, |p| p.suprafata),
        ("adaugat pe suprafata", |p| p.add_text, |p| p.suprafata),
        ("sters pe suprafata", |p| p.del_text, |p| p.suprafata),
        ("modificat pe fundal", |p| p.mod_text, |p| p.fundal),
        ("adaugat pe fundal", |p| p.add_text, |p| p.fundal),
        ("sters pe fundal", |p| p.del_text, |p| p.fundal),
        ("text pe selectie", |p| p.pe_selectie, |p| p.selectie),
        ("text pe accent", |p| p.pe_accent, |p| p.accent),
        (
            "accent ca text pe suprafata",
            |p| p.accent_text,
            |p| p.suprafata,
        ),
        ("accent ca text pe fundal", |p| p.accent_text, |p| p.fundal),
        ("text pe „editabil”", |p| p.pe_tine, |p| p.tine),
        ("„scris de tine” pe capul bazei", |p| p.tine, |p| p.cap_baza),
        ("„scris de tine” pe suprafata", |p| p.tine, |p| p.suprafata),
        // sintaxa: pe cele doua panouri si pe fundalurile blocurilor diferite
        ("cuvant cheie pe cod", |p| p.s_cuvant, |p| p.cod_fundal),
        (
            "cuvant cheie pe panoul sursa",
            |p| p.s_cuvant,
            |p| p.panou_sursa,
        ),
        (
            "cuvant cheie pe bloc modificat",
            |p| p.s_cuvant,
            |p| p.mod_fundal,
        ),
        (
            "cuvant cheie pe bloc adaugat",
            |p| p.s_cuvant,
            |p| p.add_fundal,
        ),
        (
            "cuvant cheie pe bloc sters",
            |p| p.s_cuvant,
            |p| p.del_fundal,
        ),
        (
            "cuvant cheie pe in-linie modificat",
            |p| p.s_cuvant,
            |p| p.mod_inlinie,
        ),
        (
            "cuvant cheie pe in-linie adaugat",
            |p| p.s_cuvant,
            |p| p.add_inlinie,
        ),
        (
            "cuvant cheie pe in-linie sters",
            |p| p.s_cuvant,
            |p| p.del_inlinie,
        ),
        ("sir pe cod", |p| p.s_sir, |p| p.cod_fundal),
        ("sir pe panoul sursa", |p| p.s_sir, |p| p.panou_sursa),
        ("sir pe bloc modificat", |p| p.s_sir, |p| p.mod_fundal),
        ("sir pe bloc adaugat", |p| p.s_sir, |p| p.add_fundal),
        ("sir pe bloc sters", |p| p.s_sir, |p| p.del_fundal),
        ("sir pe in-linie modificat", |p| p.s_sir, |p| p.mod_inlinie),
        ("sir pe in-linie adaugat", |p| p.s_sir, |p| p.add_inlinie),
        ("sir pe in-linie sters", |p| p.s_sir, |p| p.del_inlinie),
        ("numar pe cod", |p| p.s_numar, |p| p.cod_fundal),
        (
            "numar pe in-linie modificat",
            |p| p.s_numar,
            |p| p.mod_inlinie,
        ),
        ("variabila pe cod", |p| p.s_variabila, |p| p.cod_fundal),
        (
            "variabila pe panoul sursa",
            |p| p.s_variabila,
            |p| p.panou_sursa,
        ),
        (
            "variabila pe bloc modificat",
            |p| p.s_variabila,
            |p| p.mod_fundal,
        ),
        (
            "variabila pe bloc adaugat",
            |p| p.s_variabila,
            |p| p.add_fundal,
        ),
        (
            "variabila pe bloc sters",
            |p| p.s_variabila,
            |p| p.del_fundal,
        ),
        (
            "variabila pe in-linie modificat",
            |p| p.s_variabila,
            |p| p.mod_inlinie,
        ),
        (
            "variabila pe in-linie adaugat",
            |p| p.s_variabila,
            |p| p.add_inlinie,
        ),
        (
            "variabila pe in-linie sters",
            |p| p.s_variabila,
            |p| p.del_inlinie,
        ),
        ("comentariu pe cod", |p| p.s_comentariu, |p| p.cod_fundal),
        (
            "comentariu pe panoul sursa",
            |p| p.s_comentariu,
            |p| p.panou_sursa,
        ),
        (
            "comentariu pe bloc modificat",
            |p| p.s_comentariu,
            |p| p.mod_fundal,
        ),
        (
            "comentariu pe bloc adaugat",
            |p| p.s_comentariu,
            |p| p.add_fundal,
        ),
        (
            "comentariu pe bloc sters",
            |p| p.s_comentariu,
            |p| p.del_fundal,
        ),
    ];

    /// Abaterile acceptate, cu motivul. Nu se adauga ca sa treaca testul:
    /// fiecare e o decizie, si decizia sta in `JURNAL.md`.
    ///
    /// Un comentariu are gri; cand chiar caracterele lui sunt cele schimbate,
    /// fundalul de in-linie il duce sub 4,5:1. Acolo fundalul mai tare e semnal
    /// suplimentar peste cel al blocului, nu fundalul de referinta al textului.
    /// Decizia lui Mihai, 2026-11-17; pragul de 3,5 ramane pe ambele moduri.
    const ABATERI: &[(&str, Jeton, Jeton, f64)] = &[
        (
            "comentariu pe in-linie modificat",
            |p| p.s_comentariu,
            |p| p.mod_inlinie,
            3.5,
        ),
        (
            "comentariu pe in-linie adaugat",
            |p| p.s_comentariu,
            |p| p.add_inlinie,
            3.5,
        ),
        (
            "comentariu pe in-linie sters",
            |p| p.s_comentariu,
            |p| p.del_inlinie,
            3.5,
        ),
    ];

    const MODURI: [(&str, &Paleta); 2] = [("intunecat", &INTUNECAT), ("luminos", &LUMINOS)];

    /// Cat trebuie sa difere doua suprafete vecine ca sa se vada una pe
    /// alta, ca **raport de contrast** (nu ca diferenta de luminanta: pe
    /// fundal inchis luminanta e aproape plata, si orice prag absolut ar
    /// cere in modul intunecat trepte care l-ar face cenusiu).
    ///
    /// Pe paleta luminoasa de pana la 2026-12-07 cardul pe panza era la
    /// 1,017 si hover-ul pe card la 1,037 — adica nimic: cardurile pluteau
    /// si hover-ul nu se vedea („pe Light nu arata foarte bine"). 1,06 e
    /// pragul de la care treapta se distinge si pe un LCD de birou, si il
    /// trec amandoua paletele.
    const PAS_SUPRAFATA: f64 = 1.06;

    /// Treptele de suprafata, si cine trebuie sa se vada peste cine.
    /// `fundal` e panza, `suprafata` cardul de pe ea, `strat` randul sub
    /// mouse, `apasat` randul in timpul clicului. Zonele „sapate" nu sunt
    /// aici: in modul intunecat adancimea lor vine din umbra interioara, nu
    /// din culoarea fundului (`Sapat` in `comune.slint`).
    const TREPTE: &[(&str, Jeton, Jeton)] = &[
        ("cardul pe panza", |p| p.suprafata, |p| p.fundal),
        ("hover-ul pe card", |p| p.strat, |p| p.suprafata),
        ("apasarea pe hover", |p| p.apasat, |p| p.strat),
        ("conturul pe card", |p| p.linie, |p| p.suprafata),
    ];

    #[test]
    fn treptele_de_suprafata_se_vad_una_pe_alta_in_ambele_moduri() {
        let mut cazute = Vec::new();
        for (m, p) in MODURI {
            for &(nume, a, b) in TREPTE {
                let pas = contrast(a(p), b(p));
                if pas < PAS_SUPRAFATA {
                    cazute.push(format!("{m}: {nume}: {pas:.3} (minim {PAS_SUPRAFATA})"));
                }
            }
        }
        assert!(
            cazute.is_empty(),
            "trepte de suprafata care nu se vad:\n{}",
            cazute.join("\n")
        );
    }

    #[test]
    fn fiecare_pereche_text_fundal_trece_contrastul_aa_in_ambele_moduri() {
        let mut cazute = Vec::new();
        for (m, p) in MODURI {
            for &(nume, fg, bg) in PERECHI {
                let r = contrast(fg(p), bg(p));
                if r < AA {
                    cazute.push(format!("{m}: {nume}: {r:.2}:1 (minim {AA})"));
                }
            }
        }
        assert!(
            cazute.is_empty(),
            "contrast insuficient:\n{}",
            cazute.join("\n")
        );
    }

    #[test]
    fn abaterile_acceptate_sunt_tot_peste_minimul_notat() {
        for (m, p) in MODURI {
            for &(nume, fg, bg, minim) in ABATERI {
                let r = contrast(fg(p), bg(p));
                assert!(
                    r >= minim,
                    "{m}: {nume}: {r:.2}:1, sub {minim} notat in abateri"
                );
            }
        }
    }

    #[test]
    fn contrastul_e_calculat_ca_in_wcag() {
        // reperele din specificatie: alb/negru = 21:1, o culoare cu ea insasi = 1:1
        assert!((contrast(0xffffff, 0x000000) - 21.0).abs() < 0.01);
        assert!((contrast(LUMINOS.selectie, LUMINOS.selectie) - 1.0).abs() < 1e-9);
        // valoarea din macheta veche, respinsa: text-tert pe fundalul de cod
        assert!((contrast(0x9c978b, 0xffffff) - 2.91).abs() < 0.01);
    }

    #[test]
    fn modurile_se_aleg_dupa_nume() {
        assert_eq!(Mod::din_nume("intunecat"), Some(Mod::Intunecat));
        assert_eq!(Mod::din_nume(" Întunecat "), Some(Mod::Intunecat)); // diacritice-permise: date de test
        assert_eq!(Mod::din_nume("luminos"), Some(Mod::Luminos));
        assert_eq!(Mod::din_nume("verde"), None);
        for m in [Mod::Intunecat, Mod::Luminos] {
            assert_eq!(Mod::din_nume(m.nume()), Some(m));
        }
        assert_eq!(Mod::default(), Mod::Intunecat);
        assert_eq!(Mod::Intunecat.paleta(), &INTUNECAT);
    }

    #[test]
    fn cele_doua_palete_chiar_difera() {
        // o paleta copiata din cealalta ar trece toate testele de contrast
        assert_ne!(INTUNECAT.fundal, LUMINOS.fundal);
        assert!(
            luminanta(INTUNECAT.fundal) < 0.05,
            "fondul intunecat nu e intunecat"
        );
        assert!(
            luminanta(LUMINOS.fundal) > 0.8,
            "fondul luminos nu e luminos"
        );
        assert!(luminanta(INTUNECAT.text) > luminanta(INTUNECAT.fundal));
        assert!(luminanta(LUMINOS.text) < luminanta(LUMINOS.fundal));
    }
}
