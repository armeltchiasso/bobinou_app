//! Vectorisation : des zones de pixels aux tracés que le lissier reporte sur le
//! calque, puis le miroir.
//!
//! On suit les bords comme OpenCV (`findContours`, l'algorithme de Suzuki et Abe,
//! que porte `imageproc::contours`) et on simplifie comme `approxPolyDP` :
//! Douglas-Peucker sur les deux moitiés du contour, coupé entre deux points
//! éloignés, puis un passage qui retire les sommets presque alignés.
//!
//! Pourquoi pas `vtracer` : il refait sa propre réduction de couleurs et rend des
//! courbes de Bézier. Le tracé du prototype est un polygone par zone de ton, et
//! ce sont ses chiffres (zones, sommets, longueur tracée) qu'on doit retrouver.

use geo::{Area, Coord, Euclidean, Length, LineString, Polygon, Simplify};
use image::{GrayImage, Luma};
use imageproc::contours::{find_contours, BorderType, Contour};

use crate::redressement::{Point, PX_PAR_CM};

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Zone {
    /// Numéro du ton dans la palette réduite.
    pub ton: u32,
    pub aire_cm2: f64,
    pub perimetre_cm: f64,
    pub sommets: u32,
    pub contour_cm: Vec<Point>,
    pub trous_cm: Vec<Vec<Point>>,
}

impl Zone {
    /// Le contour puis les trous : tout ce qui se trace.
    pub fn anneaux(&self) -> impl Iterator<Item = &Vec<Point>> {
        std::iter::once(&self.contour_cm).chain(&self.trous_cm)
    }

    fn transformer(self, f: impl Fn(Point) -> Point) -> Zone {
        let anneau = |a: Vec<Point>| a.into_iter().map(&f).collect();
        Zone {
            contour_cm: anneau(self.contour_cm),
            trous_cm: self.trous_cm.into_iter().map(anneau).collect(),
            ..self
        }
    }
}

pub(crate) type Px = (f64, f64);

/// Comme `CHAIN_APPROX_SIMPLE` : on ne garde que les points où la chaîne tourne.
/// Les points reviennent dans le repère de l'image, sans le cadre ajouté.
fn sommets_de_chaine(points: &[imageproc::point::Point<i32>]) -> Vec<Px> {
    let n = points.len();
    if n < 3 {
        return points.iter().map(|p| (f64::from(p.x - 1), f64::from(p.y - 1))).collect();
    }
    let direction = |a: usize, b: usize| (points[b].x - points[a].x, points[b].y - points[a].y);
    (0..n)
        .filter(|&i| direction((i + n - 1) % n, i) != direction(i, (i + 1) % n))
        .map(|i| (f64::from(points[i].x - 1), f64::from(points[i].y - 1)))
        .collect()
}

pub(crate) fn aire(anneau: &[Px]) -> f64 {
    Polygon::new(LineString::from(anneau.to_vec()), Vec::new()).unsigned_area()
}

pub(crate) fn perimetre(anneau: &[Px]) -> f64 {
    let mut ferme = anneau.to_vec();
    if let Some(&premier) = anneau.first() {
        ferme.push(premier);
    }
    Euclidean.length(&LineString::from(ferme))
}

/// Simplification d'un contour fermé, comme `cv2.approxPolyDP(c, eps, True)`.
pub(crate) fn simplifier(contour: &[Px], eps: f64) -> Vec<Px> {
    let n = contour.len();
    if n < 3 {
        return contour.to_vec();
    }
    let d2 = |a: Px, b: Px| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2);

    // 1. deux points à peu près les plus éloignés : trois allers-retours
    let (mut depart, mut loin) = (0, 0);
    let mut le_eps = false;
    for _ in 0..3 {
        depart = (depart + loin) % n;
        let (mut max, mut rang) = (0.0, 0);
        for j in 1..n {
            let d = d2(contour[(depart + j) % n], contour[depart]);
            if d > max {
                (max, rang) = (d, j);
            }
        }
        loin = rang;
        le_eps = max <= eps * eps;
    }
    if le_eps {
        return vec![contour[depart]];
    }
    let milieu = (depart + loin) % n;

    // 2. Douglas-Peucker sur chaque moitié, extrémités fixées
    let moitie = |de: usize, a: usize| -> Vec<Px> {
        let longueur = (a + n - de) % n;
        let ls: LineString<f64> = (0..=longueur).map(|k| Coord::from(contour[(de + k) % n])).collect();
        ls.simplify(eps).0.into_iter().map(|c| (c.x, c.y)).collect()
    };
    let mut poly = moitie(depart, milieu);
    poly.pop();
    let mut retour = moitie(milieu, depart);
    retour.pop();
    poly.extend(retour);

    // 3. on retire les sommets presque alignés avec leurs voisins
    let count = poly.len();
    let mut nouveau = count;
    let mut sortie = poly.clone();
    let mut pos = count - 1;
    let lire = |pos: &mut usize| {
        let p = poly[*pos];
        *pos = (*pos + 1) % count;
        p
    };
    let mut debut = lire(&mut pos);
    let mut ecrit = pos;
    let mut pt = lire(&mut pos);
    let mut i = 0;
    while i < count && nouveau > 2 {
        let fin = lire(&mut pos);
        let (dx, dy) = (fin.0 - debut.0, fin.1 - debut.1);
        let dist = ((pt.0 - debut.0) * dy - (pt.1 - debut.1) * dx).abs();
        let produit = (pt.0 - debut.0) * (fin.0 - pt.0) + (pt.1 - debut.1) * (fin.1 - pt.1);
        if dist * dist <= 0.5 * eps * eps * (dx * dx + dy * dy) && dx != 0.0 && dy != 0.0 && produit >= 0.0 {
            nouveau -= 1;
            sortie[ecrit] = fin;
            debut = fin;
            ecrit = (ecrit + 1) % count;
            pt = lire(&mut pos);
            i += 2;
            continue;
        }
        sortie[ecrit] = pt;
        debut = pt;
        ecrit = (ecrit + 1) % count;
        pt = fin;
        i += 1;
    }
    // OpenCV garde les `nouveau` premiers points du tampon
    sortie.truncate(nouveau);
    sortie
}

/// Les bords des régions où `dedans` est vrai, comme `cv2.findContours(...,
/// CHAIN_APPROX_SIMPLE)` : les contours d'`imageproc` (type, parent) et, pour
/// chacun, ses sommets dans le repère de l'image.
pub(crate) fn suivre_bords(
    largeur: u32,
    hauteur: u32,
    dedans: impl Fn(u32, u32) -> bool,
) -> (Vec<Contour<i32>>, Vec<Vec<Px>>) {
    // un pixel de fond tout autour : OpenCV fait comme si l'image en avait un,
    // `imageproc` se trompe de type de bord sur une zone qui touche le cadre
    let masque = GrayImage::from_fn(largeur + 2, hauteur + 2, |x, y| {
        let cadre = (1..=largeur).contains(&x) && (1..=hauteur).contains(&y);
        Luma([if cadre && dedans(x - 1, y - 1) { 255 } else { 0 }])
    });
    let contours: Vec<Contour<i32>> = find_contours(&masque);
    let chaines = contours.iter().map(|c| sommets_de_chaine(&c.points)).collect();
    (contours, chaines)
}

fn en_cm(anneau: &[Px]) -> Vec<Point> {
    anneau.iter().map(|&(x, y)| Point::new(x / PX_PAR_CM, y / PX_PAR_CM)).collect()
}

/// Une zone par région fermée de chaque ton, trous compris, dans le repère de
/// l'image (y vers le bas).
pub fn vectoriser(labels: &GrayImage, tolerance_mm: f64, aire_min_cm2: f64) -> Vec<Zone> {
    let eps_px = tolerance_mm / 10.0 * PX_PAR_CM;
    let aire_min_px = aire_min_cm2 * PX_PAR_CM.powi(2);

    let mut presents = [false; 256];
    for p in labels.pixels() {
        presents[usize::from(p.0[0])] = true;
    }

    let mut zones = Vec::new();
    for ton in (0..=255u8).filter(|&t| presents[usize::from(t)]) {
        let (contours, chaines) =
            suivre_bords(labels.width(), labels.height(), |x, y| labels.get_pixel(x, y).0[0] == ton);

        for (i, c) in contours.iter().enumerate() {
            if c.border_type != BorderType::Outer || aire(&chaines[i]) < aire_min_px {
                continue;
            }
            let ext = simplifier(&chaines[i], eps_px);
            let trous: Vec<Vec<Px>> = contours
                .iter()
                .enumerate()
                .filter(|(j, t)| {
                    t.border_type == BorderType::Hole
                        && t.parent == Some(i)
                        && aire(&chaines[*j]) >= aire_min_px
                })
                .map(|(j, _)| simplifier(&chaines[j], eps_px))
                .collect();

            let aire_px = aire(&ext) - trous.iter().map(|t| aire(t)).sum::<f64>();
            let perim_px = perimetre(&ext) + trous.iter().map(|t| perimetre(t)).sum::<f64>();
            zones.push(Zone {
                ton: u32::from(ton),
                aire_cm2: aire_px / PX_PAR_CM.powi(2),
                perimetre_cm: perim_px / PX_PAR_CM,
                sommets: (ext.len() + trous.iter().map(Vec::len).sum::<usize>()) as u32,
                contour_cm: en_cm(&ext),
                trous_cm: trous.iter().map(|t| en_cm(t)).collect(),
            });
        }
    }
    zones
}

/// Le repère du tissage : y = 0 en bas, comme le PDF. On tisse de bas en haut.
pub fn vers_repere_tissage(zones: Vec<Zone>, hauteur_cm: f64) -> Vec<Zone> {
    zones.into_iter().map(|z| z.transformer(|p| Point::new(p.x, hauteur_cm - p.y))).collect()
}

/// Le calque est le carton inversé, en haute lice comme en basse lice. Sans ça,
/// rien n'est tissable.
pub fn miroir(zones: Vec<Zone>, largeur_cm: f64) -> Vec<Zone> {
    zones.into_iter().map(|z| z.transformer(|p| Point::new(largeur_cm - p.x, p.y))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn carre(x0: u32, y0: u32, cote: u32, img: &mut GrayImage, ton: u8) {
        for y in y0..y0 + cote {
            for x in x0..x0 + cote {
                img.put_pixel(x, y, Luma([ton]));
            }
        }
    }

    #[test]
    fn un_carre_troue_donne_une_zone_et_un_trou() {
        let mut img = GrayImage::new(200, 200);
        carre(20, 20, 160, &mut img, 1);
        carre(80, 80, 40, &mut img, 0);
        let zones = vectoriser(&img, 1.5, 2.0);
        let carre_troue = zones.iter().find(|z| z.ton == 1).unwrap();
        assert_eq!(carre_troue.contour_cm.len(), 4);
        assert_eq!(carre_troue.trous_cm.len(), 1);
        // centres de pixels : 159 × 159 moins le trou, bordé par ses voisins (41 × 41).
        // Le bord du trou coupe ses coins en diagonale (8-connexité) ; simplifié, il
        // devient un carré à peine tourné, comme chez OpenCV.
        let attendu = (159.0 * 159.0 - 41.0 * 41.0) / 400.0;
        assert!((carre_troue.aire_cm2 - attendu).abs() < 0.25, "{}", carre_troue.aire_cm2);
    }

    #[test]
    fn le_miroir_retourne_gauche_et_droite() {
        let z = Zone {
            ton: 0,
            aire_cm2: 1.0,
            perimetre_cm: 4.0,
            sommets: 1,
            contour_cm: vec![Point::new(10.0, 5.0)],
            trous_cm: vec![vec![Point::new(0.0, 0.0)]],
        };
        let m = miroir(vers_repere_tissage(vec![z], 100.0), 60.0);
        assert_eq!(m[0].contour_cm, vec![Point::new(50.0, 95.0)]);
        assert_eq!(m[0].trous_cm, vec![vec![Point::new(60.0, 100.0)]]);
    }

    #[test]
    fn un_cercle_se_simplifie_selon_la_tolerance() {
        let cercle: Vec<Px> =
            (0..360).map(|d| f64::from(d).to_radians()).map(|a| (100.0 * a.cos(), 100.0 * a.sin())).collect();
        let fin = simplifier(&cercle, 0.5).len();
        let large = simplifier(&cercle, 5.0).len();
        assert!(large < fin && large >= 8, "{large} / {fin}");
    }
}
