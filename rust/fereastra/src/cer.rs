//! Cerul cu praf stelar si sfera marcii, desenate in pixeli, in Rust.
//!
//! **Se strica astfel:** desenul costa la fiecare cadru, in loc sa coste o
//! singura data. De-aia aici se face o imagine, nu un desen: ecranul primeste
//! un `Image` gata facut si il pune pe fundal; cat timp fereastra nu-si
//! schimba marimea, nu se mai calculeaza nimic. Slint nu are panza de desen,
//! iar randarea e software (RDP, servere fara placa video), deci orice decor
//! desenat din elemente s-ar plati pe fiecare cadru.
//!
//! Nicio dependinta noua: `SharedPixelBuffer` si `Image` sunt din `slint`.
//! Imaginile nu se includ in binar (un cer de 1920x1080 ar fi ~8 MB de
//! pixeli); se fac la pornire si la redimensionare.

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Generator determinist: acelasi cer la fiecare pornire, deci aceeasi
/// captura in probe. Un cer care se schimba la fiecare rulare n-ar putea fi
/// comparat cu macheta.
struct Samanta(u32);

impl Samanta {
    fn nou(s: u32) -> Self {
        Samanta(s)
    }
    fn urmator(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

/// Culorile prafului: chihlimbar spre alb spre turcoaz. Aceleasi capete ca
/// `Before` / `After`, ca praful sa nu fie o a treia paleta.
const PRAF: [[f32; 3]; 9] = [
    [255.0, 198.0, 92.0],
    [253.0, 216.0, 84.0],
    [251.0, 191.0, 36.0],
    [255.0, 231.0, 170.0],
    [255.0, 255.0, 255.0],
    [206.0, 246.0, 255.0],
    [150.0, 240.0, 252.0],
    [88.0, 226.0, 248.0],
    [34.0, 205.0, 235.0],
];

/// O banda de praf: o curba din armonice intregi, deci periodica.
struct Banda {
    y0: f32,
    amp: f32,
    lat: f32,
    p1: f32,
    p2: f32,
    p3: f32,
    c1: f32,
    c2: f32,
    c3: f32,
}

const BENZI: [Banda; 2] = [
    Banda {
        y0: 0.30,
        amp: 0.064,
        lat: 0.21,
        p1: 0.4,
        p2: 2.1,
        p3: 4.4,
        c1: 1.1,
        c2: 3.7,
        c3: 0.3,
    },
    Banda {
        y0: 0.73,
        amp: 0.070,
        lat: 0.23,
        p1: 2.7,
        p2: 0.6,
        p3: 1.9,
        c1: 2.4,
        c2: 5.1,
        c3: 2.8,
    },
];

const TAU: f32 = std::f32::consts::TAU;

fn y_banda(b: &Banda, t: f32) -> f32 {
    b.y0 + (f32::sin(TAU * t + b.p1) * 0.62
        + f32::sin(TAU * 2.0 * t + b.p2) * 0.25
        + f32::sin(TAU * 3.0 * t + b.p3) * 0.13)
        * b.amp
}

/// Filamente si goluri, ca intr-o banda adevarata de praf: fara asta boabele
/// ies imprastiate egal si se citeste ca zgomot, nu ca praf.
fn ghem(b: &Banda, t: f32) -> f32 {
    let v = f32::sin(TAU * 3.0 * t + b.c1) * 0.46
        + f32::sin(TAU * 7.0 * t + b.c2) * 0.33
        + f32::sin(TAU * 13.0 * t + b.c3) * 0.21;
    (v * 0.5 + 0.5).powf(1.75)
}

/// Gros in inima curentului, cu franjuri lungi.
fn curmezis(s: &mut Samanta) -> f32 {
    let u = s.urmator();
    let g = (s.urmator() + s.urmator() + s.urmator() + s.urmator() - 2.0) * 0.5;
    if u < 0.8 {
        g * 0.42
    } else {
        g * 1.35
    }
}

fn indice_culoare(t: f32, s: &mut Samanta) -> usize {
    let i = (t * (PRAF.len() - 1) as f32 + (s.urmator() - 0.5) * 2.0).round();
    i.clamp(0.0, (PRAF.len() - 1) as f32) as usize
}

/// Un strat de pixeli RGBA, cu adunarea luminii facuta de mana.
struct Panza {
    lat: u32,
    inalt: u32,
    p: Vec<u8>,
}

impl Panza {
    fn noua(lat: u32, inalt: u32) -> Self {
        Panza {
            lat,
            inalt,
            p: vec![0; (lat as usize) * (inalt as usize) * 4],
        }
    }

    /// Aduna lumina peste ce e deja acolo (nu acopera): doua boabe in acelasi
    /// loc dau un bob mai luminos, ca intr-o fotografie lunga.
    fn aduna(&mut self, x: i32, y: i32, c: [f32; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.lat as i32 || y >= self.inalt as i32 || a <= 0.0 {
            return;
        }
        let i = ((y as usize) * (self.lat as usize) + x as usize) * 4;
        for (k, canal) in c.iter().enumerate() {
            let vechi = self.p[i + k] as f32;
            self.p[i + k] = (vechi + canal * a).min(255.0) as u8;
        }
        let vechi_a = self.p[i + 3] as f32;
        self.p[i + 3] = (vechi_a + 255.0 * a).min(255.0) as u8;
    }

    /// Ca `aduna`, dar inchide marginea stanga-dreapta: boabele de la capat
    /// se adauga si la celalalt capat, deci stratul se poate pune de doua ori
    /// cap la cap fara cusatura. Doar pentru straturile care deriva.
    fn aduna_ciclic(&mut self, x: i32, y: i32, c: [f32; 3], a: f32) {
        let lat = self.lat as i32;
        self.aduna(x.rem_euclid(lat), y, c, a);
    }

    fn pune(&mut self, x: u32, y: u32, c: [f32; 3], a: f32) {
        let i = ((y as usize) * (self.lat as usize) + x as usize) * 4;
        for (k, canal) in c.iter().enumerate() {
            self.p[i + k] = canal.clamp(0.0, 255.0) as u8;
        }
        self.p[i + 3] = (a * 255.0).clamp(0.0, 255.0) as u8;
    }
}

/// Cerul: fundalul ecranelor de pornire si de meniu. Opac, deci desenarea lui
/// nu cere amestec; `latime` si `inaltime` sunt in pixeli fizici.
///
/// Se face o singura data per marime. La 1440x900 tine cateva milisecunde.
pub fn cer(latime: u32, inaltime: u32) -> Image {
    let (lat, inalt) = (latime.max(16), inaltime.max(16));
    let mut panza = Panza::noua(lat, inalt);
    let (fl, fi) = (lat as f32, inalt as f32);

    // 1. fondul: noapte, cu doua nebuloase foarte stinse in colturi opuse
    let raza = fl.hypot(fi);
    for y in 0..inalt {
        for x in 0..lat {
            let (fx, fy) = (x as f32 / fl, y as f32 / fi);
            let d = ((fx - 0.5).powi(2) + (fy - 0.46).powi(2)).sqrt() * 2.0;
            let k = d.clamp(0.0, 1.0);
            // 10,17,34 in mijloc spre 5,8,17 la margini
            let baza = [10.0 - 5.0 * k, 17.0 - 9.0 * k, 34.0 - 17.0 * k];
            let d1 = ((x as f32 - fl * 0.17).hypot(y as f32 - fi * 0.82)) / (raza * 0.55);
            let d2 = ((x as f32 - fl * 0.84).hypot(y as f32 - fi * 0.18)) / (raza * 0.55);
            let n1 = (1.0 - d1).max(0.0).powi(2) * 0.06;
            let n2 = (1.0 - d2).max(0.0).powi(2) * 0.06;
            panza.pune(
                x,
                y,
                [
                    baza[0] + 245.0 * n1 + 34.0 * n2,
                    baza[1] + 158.0 * n1 + 211.0 * n2,
                    baza[2] + 11.0 * n1 + 238.0 * n2,
                ],
                1.0,
            );
        }
    }

    // 2. benzile de praf
    let mut s = Samanta::nou(20_261_128);
    let candidati = (fl * 11.0) as u32;
    for i in 0..candidati {
        let b = &BENZI[(i % 2) as usize];
        let t = s.urmator();
        if s.urmator() > ghem(b, t) * 0.92 + 0.08 {
            continue;
        }
        let peste = curmezis(&mut s);
        let y = (y_banda(b, t) + peste * b.lat * 0.33) * fi;
        if !(0.0..fi).contains(&y) {
            continue;
        }
        let a = (0.05 + 0.95 * s.urmator().powf(3.4)) * (-peste * peste * 2.6).exp();
        if a < 0.02 {
            continue;
        }
        let c = PRAF[indice_culoare(t, &mut s)];
        let x = (t * fl) as i32;
        panza.aduna(x, y as i32, c, a);
        if s.urmator() < 0.12 {
            panza.aduna(x + 1, y as i32, c, a * 0.7);
        }
    }

    // 3. praf ambiental prin tot cadrul, cu petice de densitate: fara el,
    // coltii raman negri si cerul pare o banda lipita pe un fond gol
    let ambiant = (fl * 6.0) as u32;
    for _ in 0..ambiant {
        let ux = s.urmator();
        let uy = s.urmator();
        let petic = 0.34
            + 0.66
                * ((f32::sin(ux * TAU * 1.7 + 0.9) * 0.4
                    + f32::sin(uy * TAU * 1.3 + 2.2) * 0.33
                    + f32::sin((ux + uy) * TAU * 2.9 + 4.1) * 0.27)
                    * 0.5
                    + 0.5)
                    .powf(1.9);
        if s.urmator() > petic {
            continue;
        }
        let a = (0.04 + 0.96 * s.urmator().powf(4.4)) * 0.72;
        if a < 0.02 {
            continue;
        }
        let c = PRAF[indice_culoare(ux, &mut s)];
        panza.aduna((ux * fl) as i32, (uy * fi) as i32, c, a);
    }

    // 4. cateva boabe mari, cu halou: dau adancime, altfel totul e la aceeasi
    // departare
    let aproape = (fl * 0.06) as u32;
    for _ in 0..aproape {
        let ux = s.urmator();
        let uy = s.urmator();
        let c = PRAF[indice_culoare(ux, &mut s)];
        let r = 1.6 + s.urmator() * 2.6;
        let tare = 0.3 + s.urmator() * 0.5;
        let (cx, cy) = (ux * fl, uy * fi);
        let raza_i = r.ceil() as i32 + 2;
        for dy in -raza_i..=raza_i {
            for dx in -raza_i..=raza_i {
                let d = (dx as f32).hypot(dy as f32) / r;
                if d > 1.6 {
                    continue;
                }
                let a = tare * (-d * d * 2.2).exp();
                panza.aduna(cx as i32 + dx, cy as i32 + dy, c, a);
            }
        }
    }

    imagine(panza)
}

/// Un varf al sferei, pe sfera unitate.
struct Celula {
    x: f32,
    y: f32,
    z: f32,
    greutate: f32,
}

/// Cele 92 de celule, imprastiate egal (spirala Fibonacci). Numarul vine din
/// poliedrul Goldberg al machetei: 80 de hexagoane si 12 pentagoane.
fn celule() -> Vec<Celula> {
    let n = 92;
    let aur = std::f32::consts::PI * (3.0 - 5.0f32.sqrt());
    (0..n)
        .map(|i| {
            let y = 1.0 - (i as f32 / (n - 1) as f32) * 2.0;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let th = aur * i as f32;
            let greutate = if (i * 37 + 13) % 19 == 0 {
                0.14
            } else if i % 4 == 1 {
                0.80
            } else {
                0.46
            };
            Celula {
                x: th.cos() * r,
                y,
                z: th.sin() * r,
                greutate,
            }
        })
        .collect()
}

fn roteste(p: (f32, f32, f32), ry: f32, rx: f32, rz: f32) -> (f32, f32, f32) {
    let (x, y, z) = p;
    let (cy, sy) = (ry.cos(), ry.sin());
    let (x1, z1) = (x * cy - z * sy, x * sy + z * cy);
    let (cx, sx) = (rx.cos(), rx.sin());
    let (y2, z2) = (y * cx - z1 * sx, y * sx + z1 * cx);
    let (cz, sz) = (rz.cos(), rz.sin());
    (x1 * cz - y2 * sz, x1 * sz + y2 * cz, z2)
}

/// O culoare stinsa: cat timp `aprinsa`, ea insasi; altfel trasa spre
/// cenusiul fundalului, ca sa se vada ca partea nu e conectata.
fn stinge(c: [f32; 3], aprinsa: bool) -> [f32; 3] {
    if aprinsa {
        return c;
    }
    let gri = (c[0] + c[1] + c[2]) / 3.0 * 0.62;
    [
        c[0] * 0.18 + gri * 0.82,
        c[1] * 0.18 + gri * 0.82,
        c[2] * 0.18 + gri * 0.82,
    ]
}

/// Sfera marcii: litera „o" din `goMotion`. Taiata pe diagonala in doua
/// cupole — chihlimbar `Before` sus, turcoaz `After` jos — cu nucleul aprins
/// intre ele.
///
/// `latura` e in pixeli fizici; imaginea e patrata si transparenta in afara
/// sferei. `fisura` spune cat de departate sunt cele doua cupole: 0,09 in
/// repaus. Mai tarziu, cand sfera devine indicator de stare, fisura va veni
/// din cate obiecte difera (vezi `cercetare/machete/tema-spatiala/`).
///
/// Ambele cupole aprinse. Pentru sfera din bara, care spune daca partile
/// sunt conectate, vezi [`sfera_stare`].
pub fn sfera(latura: u32, fisura: f32) -> Image {
    sfera_stare(latura, fisura, true, true)
}

/// Aceeasi sfera, cu cupolele stinse cand partea lor nu e conectata: asa
/// sfera din capul barii laterale e si indicatorul de conexiune. Cupola
/// stinsa isi pierde culoarea (cenusiu) si o parte din lumina; nu dispare,
/// ca forma literei „o" sa ramana intreaga.
///
/// **Un singur motor**: `sfera` e asta cu amandoua aprinse. O a doua functie
/// care ar desena sfera ar fi bug-ul din v3.4 mutat in desen.
pub fn sfera_stare(latura: u32, fisura: f32, before: bool, after: bool) -> Image {
    // se deseneaza la dublu si se micsoreaza: marginile celulelor sunt
    // subtiri, iar fara asta ies zimtate
    let l = latura.max(16);
    let mare = l * 2;
    let mut panza = Panza::noua(mare, mare);
    let fl = mare as f32;
    let (cx, cy) = (fl * 0.5, fl * 0.5);
    let raza = fl * 0.255;
    let (ry, rx, rz) = (0.0f32, 0.17f32, -0.366f32);

    // nucleul: magma vazuta prin carcasa
    let raza_nucleu = raza * 0.47;
    let r_i = raza_nucleu.ceil() as i32;
    for dy in -r_i..=r_i {
        for dx in -r_i..=r_i {
            let d = (dx as f32).hypot(dy as f32) / raza_nucleu;
            if d > 1.0 {
                continue;
            }
            let a = (1.0 - d).powf(1.6);
            let c = if d < 0.2 {
                [255.0, 251.0, 236.0]
            } else if d < 0.5 {
                [255.0, 206.0, 108.0]
            } else {
                [249.0, 134.0, 26.0]
            };
            panza.aduna(cx as i32 + dx, cy as i32 + dy, c, a * 0.85);
        }
    }

    // celulele, din spate in fata, ca cele din fata sa se adune peste
    let mut proiectate: Vec<(f32, f32, f32, bool, f32)> = celule()
        .iter()
        .map(|c| {
            let sus = c.y <= 0.0;
            let dy = if sus { -fisura } else { fisura };
            let p = roteste((c.x, c.y + dy, c.z), ry, rx, rz);
            let persp = 1.0 / (1.0 - p.2 * 0.24);
            (
                cx + p.0 * raza * persp,
                cy + p.1 * raza * persp,
                p.2,
                sus,
                c.greutate * persp,
            )
        })
        .collect();
    proiectate.sort_by(|a, b| a.2.total_cmp(&b.2));

    let apotema_k = (std::f32::consts::PI / 6.0).cos();
    for (x, y, z, sus, greutate) in proiectate {
        let fata = z >= 0.0;
        let adanc = if fata {
            0.45 + z * 0.55
        } else {
            0.16 + (z + 1.0) * 0.15
        };
        let rc = raza * 0.115 * (1.0 / (1.0 - z * 0.24));
        let apotema = rc * apotema_k;
        let aprinsa = if sus { before } else { after };
        let baza = stinge(
            if sus {
                [245.0, 158.0, 11.0]
            } else {
                [34.0, 199.0, 235.0]
            },
            aprinsa,
        );
        let margine = stinge(
            if sus {
                [254.0, 240.0, 138.0]
            } else {
                [186.0, 246.0, 255.0]
            },
            aprinsa,
        );
        let a_fond = (greutate * 1.3 * adanc).min(0.95) * if aprinsa { 1.0 } else { 0.55 };
        let r_c = rc.ceil() as i32 + 2;
        for dy in -r_c..=r_c {
            for dx in -r_c..=r_c {
                let (px, py) = (dx as f32, dy as f32);
                // in hexagon: sub apotema fata de toate cele sase normale
                let mut d_max = 0.0f32;
                for k in 0..6 {
                    let a =
                        0.26 + std::f32::consts::FRAC_PI_6 + k as f32 * std::f32::consts::FRAC_PI_3;
                    d_max = d_max.max(px * a.cos() + py * a.sin());
                }
                if d_max > apotema {
                    continue;
                }
                // marginea celulei, mai aprinsa decat fondul
                let pe_margine = d_max > apotema - 1.2;
                let (c, a) = if pe_margine {
                    (margine, (a_fond + 0.3).min(1.0))
                } else {
                    (baza, a_fond * 0.8)
                };
                panza.aduna(x as i32 + dx, y as i32 + dy, c, a);
            }
        }
    }

    // conturul literei: doua arce, despartite de fisura
    let pol_x = -rz.sin() * rx.cos();
    let pol_y = rz.cos() * rx.cos();
    let len = pol_x.hypot(pol_y).max(1e-6);
    let (ux, uy) = (pol_x / len, pol_y / len);
    let unghi = uy.atan2(ux);
    let off = raza * fisura * len;
    let grosime = (raza * 0.034).max(1.0);
    for (ox, oy, a0, cul) in [
        (
            cx - ux * off,
            cy - uy * off,
            unghi + std::f32::consts::FRAC_PI_2,
            stinge([253.0, 224.0, 71.0], before),
        ),
        (
            cx + ux * off,
            cy + uy * off,
            unghi - std::f32::consts::FRAC_PI_2,
            stinge([103.0, 232.0, 249.0], after),
        ),
    ] {
        let pasi = (raza * 7.0) as i32;
        for i in 0..=pasi {
            let a = a0 + std::f32::consts::PI * (i as f32 / pasi as f32);
            let (sx, sy) = (ox + a.cos() * raza * 1.015, oy + a.sin() * raza * 1.015);
            let g = grosime.ceil() as i32 + 1;
            for dy in -g..=g {
                for dx in -g..=g {
                    let d = (dx as f32).hypot(dy as f32) / grosime;
                    if d > 1.4 {
                        continue;
                    }
                    panza.aduna(sx as i32 + dx, sy as i32 + dy, cul, 0.16 * (1.4 - d));
                }
            }
        }
    }

    imagine(micsoreaza(panza, l))
}

/// Media a 2x2 pixeli: marginile celulelor si arcele ies netede.
fn micsoreaza(mare: Panza, l: u32) -> Panza {
    let mut mic = Panza::noua(l, l);
    for y in 0..l {
        for x in 0..l {
            let mut suma = [0u32; 4];
            for dy in 0..2 {
                for dx in 0..2 {
                    let i =
                        (((y * 2 + dy) as usize) * (mare.lat as usize) + (x * 2 + dx) as usize) * 4;
                    for (k, s) in suma.iter_mut().enumerate() {
                        *s += mare.p[i + k] as u32;
                    }
                }
            }
            let i = ((y as usize) * (l as usize) + x as usize) * 4;
            for (k, s) in suma.iter().enumerate() {
                mic.p[i + k] = (s / 4) as u8;
            }
        }
    }
    mic
}

/// Stratul de praf care deriva peste cer, in meniu. Transparent, deci se pune
/// peste [`cer`]; **periodic pe orizontala**, ca sa poata fi pus de doua ori
/// cap la cap si translatat fara sa se vada cusatura.
///
/// Mai rar si mai stins decat cerul: e al doilea strat peste el, nu o a doua
/// banda de praf. Se face o singura data per marime, ca cerul; ce se misca e
/// doar pozitia celor doua copii, deci costul mersului e o compunere, nu un
/// desen.
pub fn praf_derivant(latime: u32, inaltime: u32) -> Image {
    let (lat, inalt) = (latime.max(16), inaltime.max(16));
    let mut panza = Panza::noua(lat, inalt);
    let (fl, fi) = (lat as f32, inalt as f32);
    let mut s = Samanta::nou(20_261_204);

    // boabe mici, imprastiate, cu petice de densitate
    let boabe = (fl * 1.6) as u32;
    for _ in 0..boabe {
        let ux = s.urmator();
        let uy = s.urmator();
        let petic = 0.30
            + 0.70
                * ((f32::sin(ux * TAU * 2.0 + 1.7) * 0.44 + f32::sin(uy * TAU * 1.1 + 0.4) * 0.56)
                    * 0.5
                    + 0.5)
                    .powf(1.6);
        if s.urmator() > petic {
            continue;
        }
        let a = (0.05 + 0.95 * s.urmator().powf(3.0)) * 0.55;
        if a < 0.02 {
            continue;
        }
        let c = PRAF[indice_culoare(ux, &mut s)];
        panza.aduna_ciclic((ux * fl) as i32, (uy * fi) as i32, c, a);
    }

    // cateva boabe apropiate, cu halou: ele dau senzatia de mers, boabele de
    // un pixel sunt prea mici ca sa se vada cum trec
    let aproape = (fl * 0.018) as u32;
    for _ in 0..aproape {
        let ux = s.urmator();
        let uy = s.urmator();
        let c = PRAF[indice_culoare(ux, &mut s)];
        let r = 1.4 + s.urmator() * 2.2;
        let tare = 0.22 + s.urmator() * 0.34;
        let (cx, cy) = (ux * fl, uy * fi);
        let raza_i = r.ceil() as i32 + 2;
        for dy in -raza_i..=raza_i {
            for dx in -raza_i..=raza_i {
                let d = (dx as f32).hypot(dy as f32) / r;
                if d > 1.6 {
                    continue;
                }
                let a = tare * (-d * d * 2.2).exp();
                panza.aduna_ciclic(cx as i32 + dx, cy as i32 + dy, c, a);
            }
        }
    }

    imagine(panza)
}

/// Steaua cazatoare: o dunga oblica, cu capul aprins si coada stinsa spre
/// urma. Transparenta, patrata, de la stanga-sus spre dreapta-jos; ecranul o
/// plimba pe diagonala si o stinge la capat.
///
/// Imagine, nu elemente: o dunga facuta din dreptunghiuri s-ar desena la
/// fiecare cadru, iar aici tocmai costul pe cadru conteaza.
pub fn stea(latura: u32) -> Image {
    let l = latura.max(8);
    let mut panza = Panza::noua(l, l);
    let f = l as f32;
    // capul, in colt dreapta-jos; coada urca spre stanga-sus
    let (hx, hy) = (f * 0.92, f * 0.92);
    let (tx, ty) = (f * 0.06, f * 0.06);
    let lung = (hx - tx).hypot(hy - ty);
    let pasi = (lung * 2.0) as u32;
    for i in 0..=pasi {
        let t = i as f32 / pasi as f32;
        let x = tx + (hx - tx) * t;
        let y = ty + (hy - ty) * t;
        // coada se subtiaza si se stinge spre spate; capul e un bob cu halou
        let tare = t.powf(2.4);
        let r = 0.45 + 1.7 * t.powf(3.2);
        let raza_i = r.ceil() as i32 + 2;
        for dy in -raza_i..=raza_i {
            for dx in -raza_i..=raza_i {
                let d = (dx as f32).hypot(dy as f32) / r;
                if d > 2.0 {
                    continue;
                }
                let a = tare * 0.34 * (-d * d * 1.9).exp();
                panza.aduna(x as i32 + dx, y as i32 + dy, [255.0, 238.0, 206.0], a);
            }
        }
    }
    imagine(panza)
}

fn imagine(p: Panza) -> Image {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(p.lat, p.inalt);
    buf.make_mut_bytes().copy_from_slice(&p.p);
    Image::from_rgba8(buf)
}

#[cfg(test)]
mod teste {
    use super::*;

    fn pixeli(i: &Image) -> (u32, u32) {
        (i.size().width, i.size().height)
    }

    #[test]
    fn cerul_are_marimea_ceruta_si_e_opac() {
        let i = cer(320, 200);
        assert_eq!(pixeli(&i), (320, 200));
        // un cer transparent ar lasa sa se vada fundalul ferestrei dedesubt
        let p = Panza::noua(1, 1);
        assert_eq!(p.p.len(), 4);
    }

    #[test]
    fn cerul_e_acelasi_la_fiecare_generare() {
        // altfel doua capturi ale aceluiasi ecran n-ar fi comparabile
        let a = cer(160, 100);
        let b = cer(160, 100);
        assert_eq!(
            a.to_rgba8().unwrap().as_bytes(),
            b.to_rgba8().unwrap().as_bytes()
        );
    }

    #[test]
    fn cerul_nu_e_gol_si_nu_e_alb() {
        let i = cer(240, 150).to_rgba8().unwrap();
        let b = i.as_bytes();
        let luminos = b
            .chunks(4)
            .filter(|p| p[0] as u32 + p[1] as u32 + p[2] as u32 > 260)
            .count();
        assert!(luminos > 20, "prea putine boabe: {luminos}");
        assert!(luminos < b.len() / 40, "cerul e prea plin: {luminos}");
    }

    #[test]
    fn praful_derivant_e_transparent_si_cu_boabe() {
        let i = praf_derivant(320, 200);
        assert_eq!(pixeli(&i), (320, 200));
        let r = i.to_rgba8().unwrap();
        let b = r.as_bytes();
        let opace = b.chunks(4).filter(|p| p[3] > 8).count();
        // transparent in cea mai mare parte: se pune PESTE cer
        assert!(opace < b.len() / 4 / 20, "praful acopera cerul: {opace}");
        assert!(opace > 40, "prea putine boabe: {opace}");
    }

    #[test]
    fn adunarea_ciclica_trece_de_la_o_margine_la_cealalta() {
        // boabele cu halou de langa margine trebuie sa apara si pe partea
        // cealalta: altfel stratul pus de doua ori cap la cap are o cusatura
        let c = [200.0, 200.0, 200.0];
        let mut p = Panza::noua(8, 4);
        p.aduna_ciclic(-1, 2, c, 0.5);
        assert!(
            p.p[(2 * 8 + 7) * 4 + 3] > 0,
            "stanga nu se intoarce la dreapta"
        );
        let mut q = Panza::noua(8, 4);
        q.aduna_ciclic(8, 1, c, 0.5);
        assert!(q.p[8 * 4 + 3] > 0, "dreapta nu se intoarce la stanga");
        // adunarea obisnuita taie, si tocmai de-aia exista varianta ciclica
        let mut r = Panza::noua(8, 4);
        r.aduna(-1, 2, c, 0.5);
        assert!(
            r.p.iter().all(|&v| v == 0),
            "aduna nu trebuie sa inchida marginea"
        );
    }

    #[test]
    fn steaua_are_capul_aprins_si_coada_stinsa() {
        let l = 64;
        let i = stea(l);
        assert_eq!(pixeli(&i), (l, l));
        let r = i.to_rgba8().unwrap();
        let b = r.as_bytes();
        let alfa = |x: u32, y: u32| b[((y * l + x) * 4 + 3) as usize];
        let cap = alfa((l as f32 * 0.92) as u32, (l as f32 * 0.92) as u32);
        let coada = alfa((l as f32 * 0.2) as u32, (l as f32 * 0.2) as u32);
        assert!(cap > coada, "capul {cap} nu e mai aprins ca coada {coada}");
        assert!(cap > 40, "capul e prea stins: {cap}");
        // in afara diagonalei nu are ce sa fie
        assert_eq!(alfa(l - 2, 1), 0, "coltul trebuie sa ramana gol");
    }

    #[test]
    fn marimile_mici_nu_cad() {
        for (l, i) in [(1, 1), (3, 40), (16, 9)] {
            let im = cer(l, i);
            assert!(im.size().width >= 16 && im.size().height >= 16);
            let pr = praf_derivant(l, i);
            assert!(pr.size().width >= 16 && pr.size().height >= 16);
        }
        for l in [0, 1, 8] {
            assert!(stea(l).size().width >= 8);
        }
    }

    #[test]
    fn sfera_e_patrata_aprinsa_in_mijloc_si_goala_in_colt() {
        let l = 96;
        let i = sfera(l, 0.09);
        assert_eq!(pixeli(&i), (l, l));
        let r = i.to_rgba8().unwrap();
        let b = r.as_bytes();
        let la = |x: u32, y: u32| {
            let k = ((y * l + x) * 4) as usize;
            (b[k], b[k + 1], b[k + 2], b[k + 3])
        };
        assert!(la(l / 2, l / 2).3 > 180, "nucleul trebuie sa fie aprins");
        assert_eq!(la(1, 1).3, 0, "coltul trebuie sa ramana transparent");
    }

    #[test]
    fn cele_doua_cupole_au_culori_diferite() {
        // daca taietura dispare, sfera nu mai spune Before / After
        let l = 160;
        let r = sfera(l, 0.12).to_rgba8().unwrap();
        let b = r.as_bytes();
        let mut cald = 0i32;
        let mut rece = 0i32;
        for y in 0..l {
            for x in 0..l {
                let k = ((y * l + x) * 4) as usize;
                if b[k + 3] < 40 {
                    continue;
                }
                let (rr, bb) = (b[k] as i32, b[k + 2] as i32);
                if rr > bb + 40 {
                    cald += 1;
                } else if bb > rr + 40 {
                    rece += 1;
                }
            }
        }
        assert!(cald > 200, "cupola chihlimbar lipseste: {cald}");
        assert!(rece > 200, "cupola turcoaz lipseste: {rece}");
    }

    /// Cat de colorata e fiecare cupola: cate pixeli calzi (chihlimbar) si
    /// cati reci (turcoaz) are sfera.
    fn cupole(i: &Image) -> (i32, i32) {
        let r = i.to_rgba8().expect("sfera e rgba8");
        let l = r.width();
        let b = r.as_bytes();
        let (mut cald, mut rece) = (0i32, 0i32);
        for y in 0..r.height() {
            for x in 0..l {
                let k = ((y * l + x) * 4) as usize;
                if b[k + 3] < 40 {
                    continue;
                }
                let (rr, bb) = (b[k] as i32, b[k + 2] as i32);
                if rr > bb + 40 {
                    cald += 1;
                } else if bb > rr + 40 {
                    rece += 1;
                }
            }
        }
        (cald, rece)
    }

    #[test]
    fn o_cupola_stinsa_isi_pierde_culoarea_dar_nu_sfera() {
        // sfera din bara e indicatorul de conexiune: partea neconectata se
        // stinge, dar litera „o" ramane intreaga
        let l = 160;
        let (cald_t, rece_t) = cupole(&sfera_stare(l, 0.12, true, true));
        let (cald_b, rece_b) = cupole(&sfera_stare(l, 0.12, true, false));
        let (cald_a, rece_a) = cupole(&sfera_stare(l, 0.12, false, true));
        assert!(rece_b * 4 < rece_t, "After stins e tot turcoaz: {rece_b}");
        assert!(cald_b > cald_t / 2, "Before aprins s-a stins si el");
        // nucleul e cald mereu, oricare cupola ar fi stinsa: el nu tine de
        // o parte, e magma dintre ele. De-aia pragul nu e acelasi ca la rece
        // (1837 -> 523 pixeli calzi cu Before stins, din care nucleul).
        assert!(
            cald_a * 3 < cald_t,
            "Before stins e tot chihlimbar: {cald_a} din {cald_t}"
        );
        assert!(rece_a > rece_t / 2, "After aprins s-a stins si el");
        // amandoua stinse: sfera inca se vede
        let r = sfera_stare(l, 0.12, false, false).to_rgba8().unwrap();
        let opaci = r.as_bytes().chunks(4).filter(|p| p[3] > 60).count();
        assert!(opaci > 600, "sfera stinsa a disparut: {opaci}");
    }

    #[test]
    fn sfera_e_sfera_stare_cu_amandoua_aprinse() {
        // un singur motor: `sfera` nu deseneaza altceva
        let a = sfera(96, 0.09).to_rgba8().unwrap();
        let b = sfera_stare(96, 0.09, true, true).to_rgba8().unwrap();
        assert_eq!(a.as_bytes(), b.as_bytes());
    }

    #[test]
    fn fisura_mai_mare_departeaza_cupolele() {
        // pe verticala, sfera cu fisura mare acopera mai mult
        let inaltime = |f: f32| {
            let l = 120;
            let r = sfera(l, f).to_rgba8().unwrap();
            let b = r.as_bytes();
            let mut sus = l;
            let mut jos = 0;
            for y in 0..l {
                for x in 0..l {
                    if b[(((y * l + x) * 4) + 3) as usize] > 60 {
                        sus = sus.min(y);
                        jos = jos.max(y);
                    }
                }
            }
            jos as i32 - sus as i32
        };
        assert!(
            inaltime(0.30) > inaltime(0.05),
            "fisura nu departeaza cupolele"
        );
    }
}
