//! Découpe du calque en bandes.
//!
//! Au-delà de 20 ou 40 cm, les fils de chaîne travaillent et un trait horizontal
//! devient une dent de scie. Chaque bande porte sa ligne de cordeau et chevauche
//! la partie déjà tissée.

/// Débord d'une bande sur la partie déjà tissée.
pub const RECOUVREMENT_CM: f64 = 5.0;

/// UniFFI n'exporte pas les constantes : l'interface lit le recouvrement ici.
#[uniffi::export]
pub fn recouvrement_cm() -> f64 {
    RECOUVREMENT_CM
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Bande {
    pub numero: u32,
    /// Repère du tissage : 0 = départ, en bas.
    pub y_bas_cm: f64,
    pub y_haut_cm: f64,
    /// La ligne de repère, en bas de la bande.
    pub cordeau_cm: f64,
}

/// Bandes numérotées du bas vers le haut : on tisse et on trace de bas en haut
/// (Galice, p. 67). Chaque bande déborde vers le bas sur la partie déjà tissée.
#[uniffi::export]
pub fn decouper(hauteur_cm: f64, pas_cm: u32, recouvrement_cm: f64) -> Vec<Bande> {
    if hauteur_cm <= 0.0 || pas_cm == 0 {
        return Vec::new();
    }
    let pas = f64::from(pas_cm);
    let n = (hauteur_cm / pas).ceil() as u32;
    (0..n)
        .map(|i| {
            let base = f64::from(i) * pas;
            let debord = if i == 0 { 0.0 } else { recouvrement_cm };
            Bande {
                numero: i + 1,
                y_bas_cm: (base - debord).max(0.0),
                y_haut_cm: (base + pas).min(hauteur_cm),
                cordeau_cm: base,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cent_cm_en_bandes_de_vingt() {
        let bandes = decouper(100.0, 20, RECOUVREMENT_CM);
        assert_eq!(bandes.len(), 5);
        assert_eq!(bandes[0], Bande { numero: 1, y_bas_cm: 0.0, y_haut_cm: 20.0, cordeau_cm: 0.0 });
        assert_eq!(bandes[1], Bande { numero: 2, y_bas_cm: 15.0, y_haut_cm: 40.0, cordeau_cm: 20.0 });
        assert_eq!(bandes[4].y_haut_cm, 100.0);
    }

    #[test]
    fn la_derniere_bande_s_arrete_au_bord() {
        let bandes = decouper(110.0, 40, RECOUVREMENT_CM);
        assert_eq!(bandes.len(), 3);
        assert_eq!(bandes[2], Bande { numero: 3, y_bas_cm: 75.0, y_haut_cm: 110.0, cordeau_cm: 80.0 });
    }

    #[test]
    fn hauteur_nulle_rien_a_decouper() {
        assert!(decouper(0.0, 20, RECOUVREMENT_CM).is_empty());
    }
}
