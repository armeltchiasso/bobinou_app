//! Nettoyage des zones : un îlot plus petit que l'aire minimale est absorbé par le
//! ton majoritaire autour de lui. C'est le « moucheté devenu groupe de taches »
//! (Galice, p. 177) qu'on supprime.

use image::{GrayImage, Luma};
use imageproc::region_labelling::{connected_components, Connectivity};

/// Absorbe les îlots de moins de `aire_min_px` pixels dans leur voisinage.
///
/// Les tons sont traités dans l'ordre croissant, sur l'image déjà nettoyée des
/// tons précédents ; à égalité de voisins, le plus petit numéro de ton l'emporte.
/// C'est l'ordre du prototype, et il compte : un îlot absorbé grossit son voisin.
pub fn nettoyer(labels: &GrayImage, aire_min_px: f64) -> GrayImage {
    let (l, h) = labels.dimensions();
    let (l, h) = (l as usize, h as usize);
    let mut sortie = labels.clone();

    let mut presents = [false; 256];
    for p in labels.pixels() {
        presents[usize::from(p.0[0])] = true;
    }

    // le marquage des bords évite de compter deux fois un même pixel voisin
    let mut marque = vec![0u32; l * h];
    let mut tampon = 0u32;

    for ton in (0..=255u8).filter(|&t| presents[usize::from(t)]) {
        let masque = GrayImage::from_fn(l as u32, h as u32, |x, y| {
            Luma([if sortie.get_pixel(x, y).0[0] == ton { 255 } else { 0 }])
        });
        let composants = connected_components(&masque, Connectivity::Eight, Luma([0u8]));
        let composants = composants.as_raw();

        let n = composants.iter().copied().max().unwrap_or(0) as usize;
        let mut pixels: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        for (i, &c) in composants.iter().enumerate() {
            if c != 0 {
                pixels[c as usize].push(i);
            }
        }

        for (id, ilot) in pixels.iter().enumerate().skip(1) {
            if ilot.len() as f64 >= aire_min_px {
                continue;
            }
            tampon += 1;
            let mut voisins = [0u32; 256];
            for &i in ilot {
                let (x, y) = (i % l, i / l);
                for vy in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                    for vx in x.saturating_sub(1)..=(x + 1).min(l - 1) {
                        let j = vy * l + vx;
                        if composants[j] as usize != id && marque[j] != tampon {
                            marque[j] = tampon;
                            voisins[usize::from(sortie.as_raw()[j])] += 1;
                        }
                    }
                }
            }
            // comme `np.bincount(...).argmax()` : le premier maximum
            let (majoritaire, &nombre) =
                voisins.iter().enumerate().rev().max_by_key(|&(_, n)| n).expect("256 tons");
            if nombre == 0 {
                continue; // l'îlot couvre toute l'image
            }
            for &i in ilot {
                sortie.as_mut()[i] = majoritaire as u8;
            }
        }
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_mouchete_est_absorbe_par_son_fond() {
        let mut img = GrayImage::from_pixel(10, 10, Luma([2]));
        img.put_pixel(4, 4, Luma([7]));
        img.put_pixel(5, 5, Luma([7]));
        let net = nettoyer(&img, 3.0);
        assert!(net.pixels().all(|p| p.0[0] == 2));
    }

    #[test]
    fn une_zone_assez_grande_reste() {
        let mut img = GrayImage::from_pixel(10, 10, Luma([2]));
        for x in 0..5 {
            img.put_pixel(x, 0, Luma([1]));
        }
        assert_eq!(nettoyer(&img, 5.0), img);
    }

    #[test]
    fn a_egalite_le_plus_petit_ton_l_emporte() {
        // un pixel isolé au centre, quatre voisins de chaque ton
        let mut img =
            GrayImage::from_fn(3, 3, |x, y| Luma([if x == 0 || (x == 1 && y == 0) { 4 } else { 1 }]));
        img.put_pixel(1, 1, Luma([9]));
        let net = nettoyer(&img, 2.0);
        assert_eq!(net.get_pixel(1, 1).0[0], 1);
    }
}
