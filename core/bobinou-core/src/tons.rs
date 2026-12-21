//! Réduction de palette : k-moyennes dans l'espace Lab, où les distances
//! approchent la perception.
//!
//! Rappel métier : le nombre de tons n'est pas le bon point d'entrée — on choisit
//! d'abord la technique (aplats / hachure / chiné / demi-duite) et le nombre de tons
//! en découle (Galice, p. 61). Ici on le fixe pour mesurer, pas pour décider.
//!
//! Le prototype travaille dans le Lab 8 bits d'OpenCV : L ramené à 0–255, a et b
//! décalés de 128. L y pèse 2,55 fois plus lourd que dans le Lab de la CIE ; on
//! garde la même échelle pour retrouver les mêmes tons.

use image::{GrayImage, RgbImage};
use kmeans_colors::{get_kmeans_hamerly, Calculate};
use palette::{white_point::D65, FromColor, Lab, Srgb};

/// Tirages de k-moyennes ; on garde le plus compact, comme `cv2.kmeans(..., 5, ...)`.
const TIRAGES: u64 = 5;
const ITERATIONS: usize = 30;
const GRAINE: u64 = 20261124;

type Lab8 = Lab<D65, f32>;

/// Un pixel sRGB dans le Lab 8 bits d'OpenCV.
fn vers_lab8([r, g, b]: [u8; 3]) -> Lab8 {
    let lab: Lab<D65, f32> = Lab::from_color(Srgb::new(r, g, b).into_format::<f32>());
    Lab8::new((lab.l * 255.0 / 100.0).round(), (lab.a + 128.0).round(), (lab.b + 128.0).round())
}

/// Un centre du Lab 8 bits vers sRGB. Le prototype tronque les centres en entiers
/// avant de les convertir ; on fait de même.
fn depuis_lab8(c: Lab8) -> [u8; 3] {
    let tronque = |v: f32| v.clamp(0.0, 255.0).trunc();
    let lab = Lab::<D65, f32>::new(tronque(c.l) * 100.0 / 255.0, tronque(c.a) - 128.0, tronque(c.b) - 128.0);
    let rvb: Srgb<u8> = Srgb::from_color(lab).into_format();
    [rvb.red, rvb.green, rvb.blue]
}

/// Le résultat de la réduction : chaque pixel porte le numéro de son ton.
pub struct Reduction {
    pub labels: GrayImage,
    /// Les tons, en sRGB, dans l'ordre des numéros.
    pub centres: Vec<[u8; 3]>,
}

/// Réduit l'image à `n_tons` tons (16 au plus : un ton tient dans un octet de label).
pub fn quantifier(img: &RgbImage, n_tons: u32) -> Reduction {
    let n_tons = n_tons.clamp(1, 16) as usize;
    let points: Vec<Lab8> = img.pixels().map(|p| vers_lab8(p.0)).collect();

    let mut meilleur: Option<(f64, kmeans_colors::Kmeans<Lab8>)> = None;
    for tirage in 0..TIRAGES {
        let km = get_kmeans_hamerly(n_tons, ITERATIONS, 0.0, false, &points, GRAINE + tirage);
        let compacite: f64 = points
            .iter()
            .zip(&km.indices)
            .map(|(p, &i)| f64::from(Lab8::difference(p, &km.centroids[usize::from(i)])))
            .sum();
        if meilleur.as_ref().is_none_or(|(c, _)| compacite < *c) {
            meilleur = Some((compacite, km));
        }
    }
    let km = meilleur.expect("au moins un tirage").1;

    Reduction {
        labels: GrayImage::from_raw(img.width(), img.height(), km.indices).expect("un label par pixel"),
        centres: km.centroids.into_iter().map(depuis_lab8).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_lab_8_bits_est_celui_d_opencv() {
        // valeurs de cv2.cvtColor(..., COLOR_BGR2LAB)
        assert_eq!(vers_lab8([255, 255, 255]), Lab8::new(255.0, 128.0, 128.0));
        assert_eq!(vers_lab8([0, 0, 0]), Lab8::new(0.0, 128.0, 128.0));
        assert_eq!(vers_lab8([255, 0, 0]), Lab8::new(136.0, 208.0, 195.0));
    }

    #[test]
    fn deux_aplats_donnent_deux_tons() {
        let mut img = RgbImage::from_pixel(20, 10, image::Rgb([200, 30, 40]));
        for x in 10..20 {
            for y in 0..10 {
                img.put_pixel(x, y, image::Rgb([20, 40, 120]));
            }
        }
        let r = quantifier(&img, 2);
        assert_ne!(r.labels.get_pixel(0, 0), r.labels.get_pixel(19, 9));
        // la troncature du Lab 8 bits coûte quelques niveaux, comme dans le prototype
        let mut centres = r.centres.clone();
        centres.sort();
        for (c, attendu) in centres.iter().zip([[20, 40, 120], [200, 30, 40]]) {
            assert!(c.iter().zip(attendu).all(|(&a, b): (&u8, u8)| a.abs_diff(b) <= 5), "{c:?}");
        }
    }
}
