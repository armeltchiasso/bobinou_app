//! La chaîne complète, telle que l'interface l'appelle :
//!
//! ```text
//! photo → redressement → réduction de palette → zones fermées → vectorisation
//!       → MIROIR → PDF 1:1 découpé en BANDES avec cordeau
//! ```
//!
//! Deux étapes ne sont pas négociables, et viennent du métier (voir
//! `docs/reponses-metier.md`) : le miroir — le calque est le carton inversé — et
//! les bandes de 20 ou 40 cm, chacune avec sa ligne de cordeau.

use crate::bandes::{decouper, Bande, RECOUVREMENT_CM};
use crate::niveau::{niveau, Detail};
use crate::pdf::{self, Cartouche};
use crate::redressement::{self, Point, PX_PAR_CM};
use crate::traces::{self, Zone};
use crate::{tons, zones};

#[derive(Debug, PartialEq, thiserror::Error, uniffi::Error)]
pub enum ErreurCalque {
    #[error("photo illisible : {detail}")]
    PhotoIllisible { detail: String },
    #[error("les cotes doivent être positives")]
    CotesInvalides,
    #[error("il faut quatre coins qui forment un quadrilatère")]
    CoinsInvalides,
}

/// Un ton de la palette réduite et ce qu'il couvre de l'ouvrage.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Ton {
    /// Le numéro que portent les zones de ce ton.
    pub numero: u32,
    /// `#RRVVBB`.
    pub rvb: String,
    pub surface_cm2: f64,
    pub part_pct: f64,
}

/// Ce qu'on mesure d'un calque : de quoi juger s'il est tissable.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Mesures {
    pub zones_fermees: u32,
    pub sommets_total: u32,
    pub longueur_tracee_cm: f64,
    pub aire_min_cm2: f64,
    pub aire_q1_cm2: f64,
    pub aire_mediane_cm2: f64,
    pub aire_q3_cm2: f64,
    pub aire_max_cm2: f64,
    /// À 5 fils/cm, une zone d'un cm² fait 5 fils sur 5 duites : du bruit, pas un motif.
    pub zones_sous_1cm2: u32,
    pub pages_a4: u32,
    pub pages_par_bande: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Calque {
    pub largeur_cm: f64,
    pub hauteur_cm: f64,
    pub detail: Detail,
    pub facteur_agrandissement: f64,
    /// Du plus couvrant au moins couvrant.
    pub tons: Vec<Ton>,
    /// Dans le repère du tissage (y = 0 en bas) et déjà en miroir : prêtes à tracer.
    pub zones: Vec<Zone>,
    pub bandes: Vec<Bande>,
    pub mesures: Mesures,
}

fn quatre_coins(coins: &[Point]) -> Result<[Point; 4], ErreurCalque> {
    <[Point; 4]>::try_from(coins).map_err(|_| ErreurCalque::CoinsInvalides)
}

fn verifier_cotes(largeur_cm: f64, hauteur_cm: f64) -> Result<(), ErreurCalque> {
    // au moins un pixel de travail de chaque côté
    let minimum = 1.0 / PX_PAR_CM;
    if largeur_cm.is_finite() && hauteur_cm.is_finite() && largeur_cm >= minimum && hauteur_cm >= minimum {
        Ok(())
    } else {
        Err(ErreurCalque::CotesInvalides)
    }
}

/// Combien de fois la photo est agrandie pour atteindre l'ouvrage. Au-delà de ×10,
/// le moucheté devient tache (Galice, p. 177) : l'interface doit prévenir avant
/// même de tracer.
#[uniffi::export]
pub fn agrandissement(coins: Vec<Point>, largeur_cm: f64, hauteur_cm: f64) -> Result<f64, ErreurCalque> {
    verifier_cotes(largeur_cm, hauteur_cm)?;
    Ok(redressement::facteur_agrandissement(quatre_coins(&coins)?, largeur_cm, hauteur_cm))
}

fn mesurer(zones: &[Zone], pages_par_bande: Vec<u32>) -> Mesures {
    let mut aires: Vec<f64> = zones.iter().map(|z| z.aire_cm2).collect();
    aires.sort_by(f64::total_cmp);
    // comme le prototype : le rang entier inférieur, sans interpolation
    let quantile =
        |p: f64| aires.get((p * (aires.len().saturating_sub(1)) as f64) as usize).copied().unwrap_or(0.0);
    Mesures {
        zones_fermees: zones.len() as u32,
        sommets_total: zones.iter().map(|z| z.sommets).sum(),
        longueur_tracee_cm: zones.iter().map(|z| z.perimetre_cm).sum(),
        aire_min_cm2: quantile(0.0),
        aire_q1_cm2: quantile(0.25),
        aire_mediane_cm2: quantile(0.5),
        aire_q3_cm2: quantile(0.75),
        aire_max_cm2: quantile(1.0),
        zones_sous_1cm2: aires.iter().filter(|&&a| a < 1.0).count() as u32,
        pages_a4: pages_par_bande.iter().sum(),
        pages_par_bande,
    }
}

/// Du modèle photographié au calque : `photo` est le fichier tel quel (JPEG ou
/// PNG), `coins` les quatre coins du modèle posés par l'étudiant, en pixels de
/// la photo, dans n'importe quel ordre.
#[uniffi::export]
pub fn tracer_calque(
    photo: Vec<u8>,
    coins: Vec<Point>,
    largeur_cm: f64,
    hauteur_cm: f64,
    detail: Detail,
) -> Result<Calque, ErreurCalque> {
    verifier_cotes(largeur_cm, hauteur_cm)?;
    let coins = quatre_coins(&coins)?;
    let photo = image::load_from_memory(&photo)
        .map_err(|e| ErreurCalque::PhotoIllisible { detail: e.to_string() })?
        .to_rgb8();
    let n = niveau(detail);

    let rect =
        redressement::redresser(&photo, coins, largeur_cm, hauteur_cm).ok_or(ErreurCalque::CoinsInvalides)?;
    let reduction = tons::quantifier(&rect, n.tons);
    let labels = zones::nettoyer(&reduction.labels, n.aire_min_cm2 * PX_PAR_CM.powi(2));
    let zones = traces::vectoriser(&labels, n.tolerance_mm, n.aire_min_cm2);
    let zones = traces::miroir(traces::vers_repere_tissage(zones, hauteur_cm), largeur_cm);
    let bandes = decouper(hauteur_cm, n.pas_cm, RECOUVREMENT_CM);

    let mut comptes = vec![0u64; reduction.centres.len()];
    for p in labels.pixels() {
        comptes[usize::from(p.0[0])] += 1;
    }
    let total = labels.len() as f64;
    let mut tons: Vec<Ton> = reduction
        .centres
        .iter()
        .zip(comptes)
        .enumerate()
        .map(|(i, ([r, g, b], c))| Ton {
            numero: i as u32,
            rvb: format!("#{r:02X}{g:02X}{b:02X}"),
            surface_cm2: c as f64 / total * largeur_cm * hauteur_cm,
            part_pct: c as f64 / total * 100.0,
        })
        .collect();
    tons.sort_by(|a, b| b.surface_cm2.total_cmp(&a.surface_cm2));

    let mesures = mesurer(&zones, pdf::paginer(&bandes, largeur_cm));
    Ok(Calque {
        largeur_cm,
        hauteur_cm,
        detail,
        facteur_agrandissement: redressement::facteur_agrandissement(coins, largeur_cm, hauteur_cm),
        tons,
        zones,
        bandes,
        mesures,
    })
}

/// Le calque imprimable : un PDF A4 à l'échelle 1, bande après bande.
#[uniffi::export]
pub fn calque_pdf(calque: Calque, nom_modele: String) -> Vec<u8> {
    let cartouche = Cartouche { nom_modele: &nom_modele, niveau: calque.detail.nom() };
    pdf::ecrire_pdf(&calque.zones, &calque.bandes, calque.largeur_cm, &cartouche)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn il_faut_quatre_coins() {
        let trois = vec![Point::new(0., 0.), Point::new(1., 0.), Point::new(1., 1.)];
        assert_eq!(agrandissement(trois, 60.0, 100.0), Err(ErreurCalque::CoinsInvalides));
    }

    #[test]
    fn des_cotes_nulles_sont_refusees() {
        let coins = vec![Point::new(0., 0.), Point::new(10., 0.), Point::new(10., 10.), Point::new(0., 10.)];
        assert_eq!(agrandissement(coins, 0.0, 100.0), Err(ErreurCalque::CotesInvalides));
    }

    #[test]
    fn une_photo_illisible_est_signalee() {
        let coins = vec![Point::new(0., 0.), Point::new(10., 0.), Point::new(10., 10.), Point::new(0., 10.)];
        let r = tracer_calque(b"pas une image".to_vec(), coins, 60.0, 100.0, Detail::Large);
        assert!(matches!(r, Err(ErreurCalque::PhotoIllisible { .. })));
    }
}
