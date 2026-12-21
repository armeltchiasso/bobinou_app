//! Redressement de perspective : remettre le modèle photographié d'aplomb et à
//! l'échelle réelle de l'ouvrage.
//!
//! Les coins viennent de l'étudiant, qui les pose sur la photo : une photo
//! d'atelier est pleine de quadrilatères — murs, rails, cadres, métiers — et la
//! détection automatique s'y trompe.

use image::{Rgb, RgbImage};
use imageproc::geometric_transformations::{warp_into, Border, Interpolation, Projection};

/// Résolution de travail du redressement (≈ 50 dpi suffit pour des zones).
pub const PX_PAR_CM: f64 = 20.0;

/// Un point, en pixels de photo ou en centimètres d'ouvrage selon le contexte.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    fn distance(self, autre: Point) -> f64 {
        (self.x - autre.x).hypot(self.y - autre.y)
    }
}

/// Range 4 points en haut-gauche, haut-droit, bas-droit, bas-gauche.
pub fn ordonner_coins(coins: [Point; 4]) -> [Point; 4] {
    let somme = |p: &Point| p.x + p.y;
    let diff = |p: &Point| p.y - p.x;
    // comme numpy, à égalité c'est le premier qui l'emporte
    let premier = |cle: &dyn Fn(&Point) -> f64, plus_grand: bool| {
        let mut meilleur = coins[0];
        for p in &coins[1..] {
            let mieux = if plus_grand { cle(p) > cle(&meilleur) } else { cle(p) < cle(&meilleur) };
            if mieux {
                meilleur = *p;
            }
        }
        meilleur
    };
    [
        premier(&somme, false), // HG : x+y minimal
        premier(&diff, false),  // HD : x-y maximal
        premier(&somme, true),  // BD
        premier(&diff, true),   // BG
    ]
}

/// Combien de fois le modèle photographié est agrandi pour atteindre l'ouvrage.
///
/// Galice (p. 177) décrit exactement ce procédé et son mode de ruine : « sur une
/// maquette de 15 cm × 15 cm agrandie ne serait-ce que dix fois, le moindre petit
/// moucheté devient un groupe de taches ». C'est la variable de risque du tracé.
pub fn facteur_agrandissement(coins: [Point; 4], largeur_cm: f64, hauteur_cm: f64) -> f64 {
    let [hg, hd, bd, bg] = ordonner_coins(coins);
    let larg_px = (hd.distance(hg) + bd.distance(bg)) / 2.0;
    let haut_px = (bg.distance(hg) + bd.distance(hd)) / 2.0;
    // 1 px de photo couvre combien de cm d'ouvrage, rapporté à une impression 300 dpi
    let cm_par_px = (largeur_cm / larg_px + hauteur_cm / haut_px) / 2.0;
    cm_par_px * 300.0 / 2.54
}

/// Taille en pixels de l'image redressée.
pub fn taille_redressee(largeur_cm: f64, hauteur_cm: f64) -> (u32, u32) {
    ((largeur_cm * PX_PAR_CM).round() as u32, (hauteur_cm * PX_PAR_CM).round() as u32)
}

/// Remet le modèle d'aplomb et à l'échelle réelle de l'ouvrage.
///
/// `None` si les coins ne forment pas un quadrilatère (trois points alignés).
pub fn redresser(photo: &RgbImage, coins: [Point; 4], largeur_cm: f64, hauteur_cm: f64) -> Option<RgbImage> {
    let (l, h) = taille_redressee(largeur_cm, hauteur_cm);
    if l == 0 || h == 0 {
        return None;
    }
    let (lf, hf) = ((l - 1) as f32, (h - 1) as f32);
    let source = ordonner_coins(coins).map(|p| (p.x as f32, p.y as f32));
    let cible = [(0.0, 0.0), (lf, 0.0), (lf, hf), (0.0, hf)];
    let projection = Projection::from_control_points(source, cible)?;
    // OpenCV ramène INTER_AREA à l'interpolation bilinéaire pour une perspective
    let mut sortie = RgbImage::new(l, h);
    warp_into(photo, projection, Interpolation::Bilinear, Border::Constant(Rgb([0, 0, 0])), &mut sortie);
    Some(sortie)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_coins_se_rangent_dans_le_sens_horaire() {
        let coins = [
            Point::new(725., 1610.),
            Point::new(130., 530.),
            Point::new(135., 1600.),
            Point::new(730., 545.),
        ];
        let [hg, hd, bd, bg] = ordonner_coins(coins);
        assert_eq!((hg, hd, bd, bg), (coins[1], coins[3], coins[0], coins[2]));
    }

    #[test]
    fn un_quadrilatere_plat_ne_se_redresse_pas() {
        let photo = RgbImage::new(10, 10);
        let alignes = [Point::new(0., 0.), Point::new(1., 1.), Point::new(2., 2.), Point::new(3., 3.)];
        assert!(redresser(&photo, alignes, 10.0, 10.0).is_none());
    }
}
