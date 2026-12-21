//! Aide au cadrage : repérer les pièces sur une photo d'atelier et proposer leurs
//! coins, que l'étudiant ajuste avant de tracer.
//!
//! Une photo d'atelier contient des murs, des rails, des cadres et des métiers qui
//! sont tous des quadrilatères : chercher « le plus grand quadrilatère » s'y trompe.
//! On isole plutôt ce qui est saturé ou sombre sur un mur clair, ce qui suffit pour
//! une tapisserie accrochée — ou, pour une feuille de calque, ce qui est clair et
//! désaturé sur un fond plus sombre. C'est `prototype/trouver_coins.py`.

use image::{GrayImage, Luma, RgbImage};
use imageproc::contours::BorderType;
use imageproc::distance_transform::Norm;
use imageproc::geometry::min_area_rect;
use imageproc::morphology::{close_mut, open_mut};

use crate::calque::ErreurCalque;
use crate::redressement::{ordonner_coins, Point};
use crate::traces::{aire, perimetre, simplifier, suivre_bords, Px};

/// Une pièce trouvée sur la photo.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Piece {
    pub aire_px: f64,
    /// Haut-gauche, haut-droit, bas-droit, bas-gauche, en pixels de la photo.
    pub coins: Vec<Point>,
    /// Le rectangle droit qui l'enferme : son rapport largeur/hauteur aide à
    /// deviner les cotes de l'ouvrage.
    pub x: u32,
    pub y: u32,
    pub largeur: u32,
    pub hauteur: u32,
}

/// En dessous, ce n'est pas une pièce : une fraction de la photo.
const AIRE_MIN_FRAC: f64 = 0.02;

/// Le gris et la saturation d'OpenCV, en 8 bits.
fn gris_et_saturation([r, g, b]: [u8; 3]) -> (u8, u8) {
    let (r, g, b) = (u32::from(r), u32::from(g), u32::from(b));
    let gris = (r * 4899 + g * 9617 + b * 1868 + (1 << 13)) >> 14;
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let saturation = ((max - min) * 255 + max / 2).checked_div(max).unwrap_or(0);
    (gris as u8, saturation as u8)
}

fn masque(photo: &RgbImage, clair: bool) -> GrayImage {
    let mut m = GrayImage::from_fn(photo.width(), photo.height(), |x, y| {
        let (gris, sat) = gris_et_saturation(photo.get_pixel(x, y).0);
        let piece = if clair {
            // une feuille de calque : claire et désaturée sur un fond plus sombre
            gris > 150 && sat < 70
        } else {
            sat > 55 || gris < 110
        };
        Luma([if piece { 255 } else { 0 }])
    });
    // fermeture 25 × 25 puis ouverture 15 × 15 : on bouche les motifs, on coupe les fils
    close_mut(&mut m, Norm::LInf, 12);
    open_mut(&mut m, Norm::LInf, 7);
    m
}

/// Les pièces de la photo, de la plus grande à la plus petite.
pub fn candidats(photo: &RgbImage, clair: bool) -> Vec<Piece> {
    let m = masque(photo, clair);
    let (contours, chaines) = suivre_bords(m.width(), m.height(), |x, y| m.get_pixel(x, y).0[0] > 0);
    let aire_mini = AIRE_MIN_FRAC * f64::from(photo.width()) * f64::from(photo.height());

    let mut exterieurs: Vec<(f64, &Vec<Px>)> = contours
        .iter()
        .zip(&chaines)
        .filter(|(c, _)| c.border_type == BorderType::Outer && c.parent.is_none())
        .map(|(_, chaine)| (aire(chaine), chaine))
        .collect();
    exterieurs.sort_by(|a, b| b.0.total_cmp(&a.0));

    exterieurs
        .into_iter()
        .take_while(|(a, _)| *a >= aire_mini)
        .map(|(aire_px, chaine)| {
            let approx = simplifier(chaine, 0.02 * perimetre(chaine));
            let quad: Vec<Px> = if approx.len() == 4 {
                approx
            } else {
                // le quadrilatère minimal qui enferme la pièce : robuste aux franges
                let points: Vec<_> =
                    chaine.iter().map(|&(x, y)| imageproc::point::Point::new(x, y)).collect();
                min_area_rect(&points).iter().map(|p| (p.x, p.y)).collect()
            };
            let coins = ordonner_coins([0, 1, 2, 3].map(|i| Point::new(quad[i].0, quad[i].1)));
            let (x0, y0, x1, y1) =
                chaine.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, &(x, y)| {
                    (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y))
                });
            Piece {
                aire_px,
                coins: coins.to_vec(),
                x: x0 as u32,
                y: y0 as u32,
                largeur: (x1 - x0) as u32 + 1,
                hauteur: (y1 - y0) as u32 + 1,
            }
        })
        .collect()
}

/// Propose les coins des pièces de la photo, de la plus grande à la plus petite.
/// `clair` : la pièce est claire sur fond sombre (une feuille de calque).
/// Une proposition, pas une décision : l'étudiant vérifie à l'œil.
#[uniffi::export]
pub fn trouver_pieces(photo: Vec<u8>, clair: bool) -> Result<Vec<Piece>, ErreurCalque> {
    let photo = image::load_from_memory(&photo)
        .map_err(|e| ErreurCalque::PhotoIllisible { detail: e.to_string() })?
        .to_rgb8();
    Ok(candidats(&photo, clair))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn le_gris_et_la_saturation_sont_ceux_d_opencv() {
        // cv2.cvtColor(..., COLOR_BGR2GRAY) et COLOR_BGR2HSV
        assert_eq!(gris_et_saturation([214, 196, 170]), (198, 52));
        assert_eq!(gris_et_saturation([255, 255, 255]), (255, 0));
        assert_eq!(gris_et_saturation([0, 0, 0]), (0, 0));
        assert_eq!(gris_et_saturation([255, 0, 0]), (76, 255));
    }

    #[test]
    fn un_disque_n_est_pas_un_quadrilatere_on_l_enferme() {
        let mut photo = RgbImage::from_pixel(300, 300, Rgb([230, 225, 215]));
        for (x, y, p) in photo.enumerate_pixels_mut() {
            if (f64::from(x) - 150.0).hypot(f64::from(y) - 150.0) < 80.0 {
                *p = Rgb([30, 40, 120]);
            }
        }
        let pieces = candidats(&photo, false);
        assert_eq!(pieces.len(), 1);
        let [hg, _, bd, _] = [0, 1, 2, 3].map(|i| pieces[0].coins[i]);
        // la boîte du disque : de 70 à 230 à un pixel près
        for v in [hg.x, hg.y] {
            assert!((v - 70.0).abs() <= 2.0, "{v}");
        }
        for v in [bd.x, bd.y] {
            assert!((v - 230.0).abs() <= 2.0, "{v}");
        }
    }

    #[test]
    fn un_mur_vide_ne_donne_rien() {
        let photo = RgbImage::from_pixel(100, 100, Rgb([230, 225, 215]));
        assert!(candidats(&photo, false).is_empty());
    }
}
