//! Chiffrage matière, chaîne comptée à part :
//!
//! ```text
//! trame  = surface_m2 × consommation_kg_m2 × (1 + marge)
//! chaîne = fils_par_cm × largeur_cm × longueur_m / métrage_au_kilo
//! ```
//!
//! Les plages viennent de Galice 1985 (docs/reponses-metier.md) : consommation
//! 1 à 2 kg/m² (p. 61), contextures p. 22. La contexture se choisit par RANG
//! entier de la table — le métrage au kilo et les fils/cm montent ensemble.

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Contexture {
    pub metrage_au_kilo: f64,
    /// La pienne fait 10 cm.
    pub fils_par_pienne_min: f64,
    pub fils_par_pienne_max: f64,
    pub etiquette: String,
}

impl Contexture {
    /// Milieu de la fourchette, en fils au centimètre.
    pub fn fils_par_cm(&self) -> f64 {
        (self.fils_par_pienne_min + self.fils_par_pienne_max) / 2.0 / 10.0
    }
}

/// Galice p. 22, chaîne laine.
const TABLE: [(f64, f64, f64, &str); 7] = [
    (750.0, 20.0, 24.0, "750 · 6 brins"),
    (750.0, 26.0, 28.0, "750 · 4-5 brins + coton 20/36"),
    (750.0, 28.0, 30.0, "750 · 1 brin de Smyrne"),
    (750.0, 30.0, 34.0, "750 · 4-5 brins + coton 20/27"),
    (1250.0, 36.0, 40.0, "1250 · 3-4 brins"),
    (1250.0, 40.0, 44.0, "1250 · 2-3 brins"),
    (1650.0, 50.0, 62.0, "1650 · 1 brin"),
];

#[uniffi::export]
pub fn contextures() -> Vec<Contexture> {
    TABLE
        .iter()
        .map(|&(metrage, min, max, etiquette)| Contexture {
            metrage_au_kilo: metrage,
            fils_par_pienne_min: min,
            fils_par_pienne_max: max,
            etiquette: etiquette.to_owned(),
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Chiffrage {
    pub trame_kg: f64,
    pub chaine_kg: f64,
    pub total_kg: f64,
}

#[derive(Debug, PartialEq, thiserror::Error, uniffi::Error)]
pub enum ErreurChiffrage {
    #[error("les cotes doivent être positives")]
    CotesInvalides,
    #[error("pas de contexture au rang {rang}")]
    ContextureInconnue { rang: u32 },
}

#[uniffi::export]
pub fn chiffrer(
    largeur_cm: f64,
    hauteur_cm: f64,
    consommation_kg_m2: f64,
    marge: f64,
    montage_m: f64,
    rang_contexture: u32,
) -> Result<Chiffrage, ErreurChiffrage> {
    if largeur_cm <= 0.0 || hauteur_cm <= 0.0 {
        return Err(ErreurChiffrage::CotesInvalides);
    }
    let contexture = contextures()
        .into_iter()
        .nth(rang_contexture as usize)
        .ok_or(ErreurChiffrage::ContextureInconnue { rang: rang_contexture })?;

    let trame_kg = largeur_cm * hauteur_cm / 1e4 * consommation_kg_m2 * (1.0 + marge);
    let longueur_m = hauteur_cm / 100.0 + montage_m;
    let chaine_kg = contexture.fils_par_cm() * largeur_cm * longueur_m / contexture.metrage_au_kilo;
    Ok(Chiffrage { trame_kg, chaine_kg, total_kg: trame_kg + chaine_kg })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le point nominal de `sensibilite.py` (fonction `oat`) pour 60 × 100 cm.
    #[test]
    fn retrouve_le_nominal_du_prototype() {
        let c = chiffrer(60.0, 100.0, 1.5, 0.15, 0.45, 4).unwrap();
        assert!((c.trame_kg - 1.035).abs() < 1e-9);
        assert!((c.chaine_kg - 0.264_48).abs() < 1e-9);
        assert!((c.total_kg - 1.299_48).abs() < 1e-9);
    }

    #[test]
    fn refuse_un_rang_hors_table() {
        assert_eq!(
            chiffrer(60.0, 100.0, 1.5, 0.15, 0.45, 7),
            Err(ErreurChiffrage::ContextureInconnue { rang: 7 })
        );
    }

    #[test]
    fn refuse_des_cotes_nulles() {
        assert_eq!(chiffrer(0.0, 100.0, 1.5, 0.15, 0.45, 4), Err(ErreurChiffrage::CotesInvalides));
    }
}
