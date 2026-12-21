//! Le cœur doit retrouver les chiffres du prototype Python.
//!
//! Les références sont produites par `prototype/references.py` dans
//! `tests/references/<cas>/`. Chaque étape repart de la sortie Python de l'étape
//! d'avant, pour qu'un écart se lise là où il naît. Un cas ajouté est testé sans
//! toucher à ce fichier ; les vraies photos restent hors dépôt :
//!
//! ```text
//! python prototype/references.py --photo IMG_1217.jpeg --coins "..." \
//!     --largeur 60 --hauteur 100 --nom IMG_1217 --sortie ~/bobinou-references
//! BOBINOU_REFERENCES=~/bobinou-references cargo test
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use bobinou_core::redressement::{self, Point};
use bobinou_core::{bandes, coins as cadrage, pdf, tons, tracer_calque, traces, zones, Detail};
use image::RgbImage;
use serde_json::Value;

/// Les cas versionnés, plus ceux d'un dossier hors dépôt désigné par
/// `BOBINOU_REFERENCES` (les vraies photos, qu'on ne versionne pas).
fn cas() -> Vec<PathBuf> {
    let mut racines = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/references")];
    racines.extend(std::env::var_os("BOBINOU_REFERENCES").map(PathBuf::from));
    let mut cas: Vec<_> = racines
        .iter()
        .flat_map(|r| fs::read_dir(r).unwrap_or_else(|e| panic!("{r:?} : {e}")))
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("references.json").exists())
        .collect();
    cas.sort();
    assert!(!cas.is_empty());
    cas
}

fn references(dossier: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(dossier.join("references.json")).unwrap()).unwrap()
}

fn rvb(chemin: &Path) -> RgbImage {
    image::open(chemin).unwrap().to_rgb8()
}

fn coins(r: &Value) -> [Point; 4] {
    let c: Vec<Point> = r["coins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| Point::new(p[0].as_f64().unwrap(), p[1].as_f64().unwrap()))
        .collect();
    [c[0], c[1], c[2], c[3]]
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

// --------------------------------------------------------------------------- //
// 0. Cadrage : les pièces et leurs coins (trouver_coins.py)
// --------------------------------------------------------------------------- //

fn comparer_pieces(obtenues: &[bobinou_core::Piece], attendues: &Value, quoi: &str) {
    let attendues = attendues.as_array().unwrap();
    assert_eq!(obtenues.len(), attendues.len(), "{quoi} : nombre de pièces");
    for (rust, py) in obtenues.iter().zip(attendues) {
        let aire = f(&py["aire"]);
        assert!((rust.aire_px - aire).abs() <= 0.01 * aire, "{quoi} : aire {} contre {aire}", rust.aire_px);
        for (c, p) in rust.coins.iter().zip(py["coins"].as_array().unwrap()) {
            let d = (c.x - f(&p[0])).hypot(c.y - f(&p[1]));
            assert!(d <= 3.0, "{quoi} : coin {c:?} contre {p} ({d:.1} px)");
        }
    }
}

#[test]
fn cadrage_retrouve_le_prototype() {
    for dossier in cas() {
        let r = references(&dossier);
        comparer_pieces(&cadrage::candidats(&rvb(&dossier.join("photo.png")), false), &r["pieces"], "photo");
        if dossier.join("feuille.png").exists() {
            let obtenues = cadrage::candidats(&rvb(&dossier.join("feuille.png")), true);
            comparer_pieces(&obtenues, &r["pieces_claires"], "feuille claire");
        }
    }
}

// --------------------------------------------------------------------------- //
// 1. Redressement
// --------------------------------------------------------------------------- //

#[test]
fn redressement_retrouve_le_prototype() {
    for dossier in cas() {
        let r = references(&dossier);
        let (largeur, hauteur) = (f(&r["largeur_cm"]), f(&r["hauteur_cm"]));
        let coins = coins(&r);

        let ordonnes = redressement::ordonner_coins(coins);
        for (rust, py) in ordonnes.iter().zip(r["coins_ordonnes"].as_array().unwrap()) {
            assert_eq!((rust.x, rust.y), (f(&py[0]), f(&py[1])), "{dossier:?}");
        }

        let facteur = redressement::facteur_agrandissement(coins, largeur, hauteur);
        assert!((facteur - f(&r["facteur_agrandissement"])).abs() < 1e-3, "{facteur}");

        let attendu = rvb(&dossier.join("redresse.png"));
        let obtenu =
            redressement::redresser(&rvb(&dossier.join("photo.png")), coins, largeur, hauteur).unwrap();
        assert_eq!(obtenu.dimensions(), attendu.dimensions());
        // OpenCV interpole en virgule fixe (1/32 de pixel) : on tolère l'arrondi,
        // pas un décalage. Un pixel de décalage ferait des écarts de dizaines de
        // niveaux sur chaque bord.
        let ecarts: Vec<u8> =
            obtenu.as_raw().iter().zip(attendu.as_raw()).map(|(a, b)| a.abs_diff(*b)).collect();
        let moyen = ecarts.iter().map(|&e| f64::from(e)).sum::<f64>() / ecarts.len() as f64;
        let gros = ecarts.iter().filter(|&&e| e > 8).count() as f64 / ecarts.len() as f64;
        assert!(moyen < 0.5, "écart moyen {moyen:.3} niveau(x) sur {dossier:?}");
        assert!(gros < 1e-3, "{:.4} % de pixels à plus de 8 niveaux", gros * 100.0);
    }
}

// --------------------------------------------------------------------------- //
// 2. Réduction de palette
// --------------------------------------------------------------------------- //

fn niveaux(r: &Value) -> &Vec<Value> {
    r["niveaux"].as_array().unwrap()
}

fn tons_du_niveau(nom: &str) -> u32 {
    match nom {
        "fin" => 16,
        "moyen" => 12,
        "large" => 6,
        autre => panic!("niveau inconnu {autre}"),
    }
}

fn distance_rvb(a: [u8; 3], b: [u8; 3]) -> f64 {
    a.iter().zip(b).map(|(&x, y)| (f64::from(x) - f64::from(y)).powi(2)).sum::<f64>().sqrt()
}

#[test]
fn reduction_de_palette_retrouve_le_prototype() {
    for dossier in cas() {
        let r = references(&dossier);
        let rect = rvb(&dossier.join("redresse.png"));
        for n in niveaux(&r) {
            let nom = n["niveau"].as_str().unwrap();
            let red = tons::quantifier(&rect, tons_du_niveau(nom));
            let total = f64::from(rect.width() * rect.height());
            let part =
                |t: usize| red.labels.pixels().filter(|p| usize::from(p.0[0]) == t).count() as f64 / total;

            // Les k-moyennes partent au hasard : les tons ne sortent pas dans le même
            // ordre, et les petits tons faits des pixels de bord (les mélanges) ne
            // tombent pas au même endroit. Les tons qui comptent, si.
            let seuil = if nom == "large" { 0.0 } else { 0.02 };
            for (py_rvb, py_part) in
                n["centres_rvb"].as_array().unwrap().iter().zip(n["part_brute"].as_array().unwrap())
            {
                let py_part = f(py_part);
                if py_part < seuil {
                    continue;
                }
                let py_rvb = [0, 1, 2].map(|i| py_rvb[i].as_u64().unwrap() as u8);
                let (t, &rust_rvb) = red
                    .centres
                    .iter()
                    .enumerate()
                    .min_by(|a, b| distance_rvb(*a.1, py_rvb).total_cmp(&distance_rvb(*b.1, py_rvb)))
                    .unwrap();
                let d = distance_rvb(rust_rvb, py_rvb);
                assert!(d < 6.0, "{nom} : ton {py_rvb:?} retrouvé en {rust_rvb:?} (écart {d:.1})");
                let ecart = (part(t) - py_part).abs() * 100.0;
                assert!(
                    ecart < 0.5,
                    "{nom} : ton {py_rvb:?} couvre {:.2} % contre {:.2} %",
                    part(t) * 100.0,
                    py_part * 100.0
                );
            }
        }
    }
}

// --------------------------------------------------------------------------- //
// 3. Nettoyage des zones sous l'aire minimale
// --------------------------------------------------------------------------- //

fn aire_min_cm2(nom: &str) -> f64 {
    match nom {
        "fin" => 0.5,
        "moyen" => 2.0,
        "large" => 8.0,
        autre => panic!("niveau inconnu {autre}"),
    }
}

fn gris(chemin: &Path) -> image::GrayImage {
    image::open(chemin).unwrap().to_luma8()
}

#[test]
fn nettoyage_retrouve_le_prototype() {
    for dossier in cas() {
        let r = references(&dossier);
        for n in niveaux(&r) {
            let nom = n["niveau"].as_str().unwrap();
            let tons = gris(&dossier.join(format!("{nom}_tons.png")));
            let attendu = gris(&dossier.join(format!("{nom}_nets.png")));
            let aire_min_px = aire_min_cm2(nom) * redressement::PX_PAR_CM.powi(2);
            let obtenu = zones::nettoyer(&tons, aire_min_px);
            // même algorithme, mêmes règles d'égalité : au pixel près
            let differents = obtenu.pixels().zip(attendu.pixels()).filter(|(a, b)| a != b).count();
            assert_eq!(differents, 0, "{nom} : {differents} pixels diffèrent sur {dossier:?}");
        }
    }
}

// --------------------------------------------------------------------------- //
// 4. Vectorisation, simplification et miroir
// --------------------------------------------------------------------------- //

fn tolerance_mm(nom: &str) -> f64 {
    match nom {
        "fin" => 0.6,
        "moyen" => 1.5,
        "large" => 3.0,
        autre => panic!("niveau inconnu {autre}"),
    }
}

fn boite(points: impl Iterator<Item = (f64, f64)>) -> [f64; 4] {
    points.fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |[x0, y0, x1, y1], (x, y)| {
        [x0.min(x), y0.min(y), x1.max(x), y1.max(y)]
    })
}

#[test]
fn vectorisation_retrouve_le_prototype() {
    for dossier in cas() {
        let r = references(&dossier);
        let (largeur, hauteur) = (f(&r["largeur_cm"]), f(&r["hauteur_cm"]));
        for n in niveaux(&r) {
            let nom = n["niveau"].as_str().unwrap();
            let nets = gris(&dossier.join(format!("{nom}_nets.png")));
            let zones = traces::vectoriser(&nets, tolerance_mm(nom), aire_min_cm2(nom));
            let zones = traces::miroir(traces::vers_repere_tissage(zones, hauteur), largeur);
            let py = n["zones"].as_array().unwrap();
            let m = &n["mesures"];

            // le suivi de bord est le même algorithme : les zones sont les mêmes
            assert_eq!(zones.len() as u64, m["zones_fermees"].as_u64().unwrap(), "{nom} : nombre de zones");

            for z in py {
                let ton = z["ton"].as_u64().unwrap() as u32;
                let aire = f(&z["aire_cm2"]);
                let rust = zones
                    .iter()
                    .filter(|r| r.ton == ton)
                    .min_by(|a, b| (a.aire_cm2 - aire).abs().total_cmp(&(b.aire_cm2 - aire).abs()))
                    .unwrap_or_else(|| panic!("{nom} : ton {ton} absent"));
                // la simplification ne choisit pas toujours les mêmes sommets ; chaque
                // côté reste à moins d'une tolérance du bord, ce qui borne l'écart d'aire
                let marge = 0.01 * aire + 0.5 * f(&z["perimetre_cm"]) * tolerance_mm(nom) / 10.0;
                assert!(
                    (rust.aire_cm2 - aire).abs() <= marge,
                    "{nom} : aire {} contre {aire}",
                    rust.aire_cm2
                );
                assert_eq!(
                    rust.trous_cm.len() as u64,
                    z["trous"].as_u64().unwrap(),
                    "{nom} : trous du ton {ton}"
                );
                // miroir et repère du tissage : la zone est au même endroit
                let attendu = boite(z["contour_cm"].as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))));
                let obtenu = boite(rust.contour_cm.iter().map(|p| (p.x, p.y)));
                for (a, b) in attendu.iter().zip(obtenu) {
                    assert!((a - b).abs() < 0.2, "{nom} : boîte {obtenu:?} contre {attendu:?}");
                }
            }

            let sommets: u32 = zones.iter().map(|z| z.sommets).sum();
            let sommets_py = m["sommets_total"].as_u64().unwrap() as f64;
            assert!(
                (f64::from(sommets) - sommets_py).abs() <= 0.1 * sommets_py,
                "{nom} : {sommets} sommets contre {sommets_py}"
            );
            let longueur: f64 = zones.iter().map(|z| z.perimetre_cm).sum();
            let longueur_py = f(&m["longueur_tracee_cm"]);
            assert!(
                (longueur - longueur_py).abs() <= 0.02 * longueur_py,
                "{nom} : {longueur:.1} cm tracés contre {longueur_py}"
            );
            eprintln!(
                "{nom} : {} zones, {sommets} sommets ({sommets_py}), {longueur:.1} cm ({longueur_py})",
                zones.len()
            );
        }
    }
}

// --------------------------------------------------------------------------- //
// 5. PDF 1:1 en bandes
// --------------------------------------------------------------------------- //

fn pas_cm(nom: &str) -> u32 {
    if nom == "large" {
        40
    } else {
        20
    }
}

#[test]
fn pdf_retrouve_la_pagination_du_prototype() {
    for dossier in cas() {
        let r = references(&dossier);
        let (largeur, hauteur) = (f(&r["largeur_cm"]), f(&r["hauteur_cm"]));
        for n in niveaux(&r) {
            let nom = n["niveau"].as_str().unwrap();
            let m = &n["mesures"];
            let bandes = bandes::decouper(hauteur, pas_cm(nom), bandes::RECOUVREMENT_CM);
            let cordeaux: Vec<f64> = bandes.iter().map(|b| b.cordeau_cm).collect();
            let cordeaux_py: Vec<f64> = m["cordeaux_cm"].as_array().unwrap().iter().map(f).collect();
            assert_eq!(cordeaux, cordeaux_py, "{nom}");

            let par_bande = pdf::paginer(&bandes, largeur);
            let par_bande_py: Vec<u32> =
                m["pages_par_bande"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
            assert_eq!(par_bande, par_bande_py, "{nom}");

            let nets = gris(&dossier.join(format!("{nom}_nets.png")));
            let zones = traces::vectoriser(&nets, tolerance_mm(nom), aire_min_cm2(nom));
            let zones = traces::miroir(traces::vers_repere_tissage(zones, hauteur), largeur);
            let cartouche = pdf::Cartouche { nom_modele: "essai", niveau: nom };
            let pages = pdf::pages(&zones, &bandes, largeur, &cartouche);
            assert_eq!(pages.len() as u64, m["pages_a4"].as_u64().unwrap(), "{nom}");
        }
    }
}

// --------------------------------------------------------------------------- //
// La chaîne complète, de la photo au calque
// --------------------------------------------------------------------------- //

#[test]
fn la_chaine_complete_retrouve_le_prototype() {
    for dossier in cas() {
        let r = references(&dossier);
        let (largeur, hauteur) = (f(&r["largeur_cm"]), f(&r["hauteur_cm"]));
        let photo = fs::read(dossier.join("photo.png")).unwrap();
        for n in niveaux(&r) {
            let nom = n["niveau"].as_str().unwrap();
            let detail = match nom {
                "fin" => Detail::Fin,
                "moyen" => Detail::Moyen,
                _ => Detail::Large,
            };
            let calque = tracer_calque(photo.clone(), coins(&r).to_vec(), largeur, hauteur, detail).unwrap();
            let m = &n["mesures"];
            let zones_py = m["zones_fermees"].as_u64().unwrap();
            let zones = f64::from(calque.mesures.zones_fermees);
            eprintln!(
                "{nom} : {zones} zones ({zones_py}), {:.1} cm tracés ({}), médiane {:.2} cm² ({})",
                calque.mesures.longueur_tracee_cm,
                m["longueur_tracee_cm"],
                calque.mesures.aire_mediane_cm2,
                m["aire_zone_cm2"]["mediane"]
            );
            assert_eq!(u64::from(calque.mesures.pages_a4), m["pages_a4"].as_u64().unwrap(), "{nom}");

            // Les k-moyennes ne tirent pas les mêmes petits tons de bord : d'une graine
            // à l'autre, le prototype lui-même fait naître ou disparaître des zones.
            // Le cœur doit tomber dans sa dispersion (à l'écart de vectorisation près).
            let d = &n["dispersion"];
            let (zmin, zmax) = (f(&d["zones"][0]), f(&d["zones"][1]));
            assert!((zmin..=zmax).contains(&zones), "{nom} : {zones} zones hors de [{zmin}, {zmax}]");
            let (lmin, lmax) = (f(&d["longueur_tracee_cm"][0]), f(&d["longueur_tracee_cm"][1]));
            let longueur = calque.mesures.longueur_tracee_cm;
            assert!(
                (0.99 * lmin..=1.01 * lmax).contains(&longueur),
                "{nom} : {longueur:.1} cm tracés hors de [{lmin:.1}, {lmax:.1}]"
            );

            for t in m["surface_par_ton"].as_array().unwrap() {
                if f(&t["part_pct"]) < 2.0 {
                    continue;
                }
                let hex = t["rvb"].as_str().unwrap();
                let py = [1, 3, 5].map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap());
                let proche = calque
                    .tons
                    .iter()
                    .min_by(|a, b| {
                        let d = |t: &bobinou_core::Ton| distance_rvb(hex_rvb(&t.rvb), py);
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap();
                assert!(distance_rvb(hex_rvb(&proche.rvb), py) < 6.0, "{nom} : {hex} contre {}", proche.rvb);
                assert!(
                    (proche.part_pct - f(&t["part_pct"])).abs() < 0.5,
                    "{nom} : {hex} couvre {:.1} % contre {}",
                    proche.part_pct,
                    t["part_pct"]
                );
            }
        }
    }
}

fn hex_rvb(hex: &str) -> [u8; 3] {
    [1, 3, 5].map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
}
