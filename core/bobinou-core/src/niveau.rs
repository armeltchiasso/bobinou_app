//! Le curseur de détail de l'écran Calque : un seul réglage, trois conséquences.
//!
//! Le pas des bandes en découle : « vingt centimètres de haut pour une composition
//! à motifs détaillés et quarante centimètres pour une composition à motifs
//! larges » (Galice, p. 69).

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Detail {
    Fin,
    Moyen,
    Large,
}

impl Detail {
    /// Le nom que porte le cartouche du calque.
    pub fn nom(self) -> &'static str {
        match self {
            Detail::Fin => "fin",
            Detail::Moyen => "moyen",
            Detail::Large => "large",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Niveau {
    /// Taille de la palette réduite.
    pub tons: u32,
    /// Une zone plus petite est absorbée par sa voisine.
    pub aire_min_cm2: f64,
    /// Simplification du polygone.
    pub tolerance_mm: f64,
    /// Hauteur d'une bande.
    pub pas_cm: u32,
}

#[uniffi::export]
pub fn niveau(detail: Detail) -> Niveau {
    match detail {
        Detail::Fin => Niveau { tons: 16, aire_min_cm2: 0.5, tolerance_mm: 0.6, pas_cm: 20 },
        Detail::Moyen => Niveau { tons: 12, aire_min_cm2: 2.0, tolerance_mm: 1.5, pas_cm: 20 },
        Detail::Large => Niveau { tons: 6, aire_min_cm2: 8.0, tolerance_mm: 3.0, pas_cm: 40 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seul_le_large_passe_a_40_cm() {
        assert_eq!(niveau(Detail::Fin).pas_cm, 20);
        assert_eq!(niveau(Detail::Moyen).pas_cm, 20);
        assert_eq!(niveau(Detail::Large).pas_cm, 40);
    }
}
