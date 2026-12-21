//! Le PDF 1:1, découpé en bandes.
//!
//! Une page A4 porte : le tracé détouré à sa zone utile, la ligne de cordeau en
//! pointillé orange, la zone de recouvrement hachurée, le bord de l'ouvrage en
//! tireté, des repères de coupe aux quatre coins, un cartouche
//! (`bande n/N · page c/C · MIROIR`) et un témoin d'échelle de 100 mm. Si ce témoin
//! ne mesure pas 100 mm sur le papier, l'impression n'est pas à 100 % et tout le
//! reste est faux.
//!
//! Le PDF a son origine en bas à gauche, comme le tissage : le repère des zones
//! (y = 0 au départ, en bas) s'y pose tel quel.

use printpdf::{
    BuiltinFont, Color, CurTransMat, Line, LineDashPattern, LinePoint, Mm, Op, PaintMode, PdfDocument,
    PdfFontHandle, PdfPage, PdfSaveOptions, Point, Polygon, PolygonRing, Pt, Rect, Rgb, TextItem,
    WindingOrder,
};

use crate::bandes::Bande;
use crate::traces::Zone;

/// Un millimètre, en points PDF.
const MM: f32 = 72.0 / 25.4;
const PAGE_L: f32 = 210.0 * MM;
const PAGE_H: f32 = 297.0 * MM;
const MARGE: f32 = 10.0 * MM;
/// La hauteur du cartouche, sous la zone utile.
const CARTOUCHE: f32 = 12.0 * MM;
const UTILE_L: f32 = PAGE_L - 2.0 * MARGE;
const UTILE_H: f32 = PAGE_H - 2.0 * MARGE - CARTOUCHE;
/// Le témoin d'échelle.
pub const TEMOIN_MM: f32 = 100.0;
/// Chasse de « témoin 100 mm » en Helvetica, en millièmes de corps (métriques AFM).
const CHASSE_TEMOIN: f32 = 6.891;

/// Combien de pages A4 pour une bande : colonnes × lignes de zone utile.
fn grille(bande: &Bande, largeur_cm: f64) -> (u32, u32) {
    let l = (largeur_cm * 10.0) as f32 * MM;
    let h = ((bande.y_haut_cm - bande.y_bas_cm) * 10.0) as f32 * MM;
    ((l / UTILE_L).ceil() as u32, (h / UTILE_H).ceil() as u32)
}

/// Le nombre de pages de chaque bande, sans écrire le PDF.
pub fn paginer(bandes: &[Bande], largeur_cm: f64) -> Vec<u32> {
    bandes.iter().map(|b| grille(b, largeur_cm)).map(|(c, l)| c * l).collect()
}

fn pt(x: f32, y: f32) -> LinePoint {
    LinePoint { p: Point { x: Pt(x), y: Pt(y) }, bezier: false }
}

fn trait_(x1: f32, y1: f32, x2: f32, y2: f32) -> Op {
    Op::DrawLine { line: Line { points: vec![pt(x1, y1), pt(x2, y2)], is_closed: false } }
}

fn gris(v: f32) -> Color {
    Color::Rgb(Rgb::new(v, v, v, None))
}

fn rvb(r: f32, g: f32, b: f32) -> Color {
    Color::Rgb(Rgb::new(r, g, b, None))
}

fn plume(ops: &mut Vec<Op>, couleur: Color, epaisseur: f32) {
    ops.push(Op::SetOutlineColor { col: couleur });
    ops.push(Op::SetOutlineThickness { pt: Pt(epaisseur) });
}

fn tirets(ops: &mut Vec<Op>, motif: &[f32]) {
    ops.push(Op::SetLineDashPattern { dash: LineDashPattern::new(0.0, motif) });
}

fn texte(ops: &mut Vec<Op>, x: f32, y: f32, corps: f32, s: String) {
    ops.push(Op::StartTextSection);
    ops.push(Op::SetFont { font: PdfFontHandle::Builtin(BuiltinFont::Helvetica), size: Pt(corps) });
    ops.push(Op::SetTextCursor { pos: Point { x: Pt(x), y: Pt(y) } });
    ops.push(Op::ShowText { items: vec![TextItem::Text(s)] });
    ops.push(Op::EndTextSection);
}

/// Ce qui est écrit dans le cartouche de chaque page.
pub struct Cartouche<'a> {
    pub nom_modele: &'a str,
    pub niveau: &'a str,
}

/// Une page : la portion (`col`, `lig`) de la bande.
fn page(
    zones: &[Zone],
    bande: &Bande,
    total_bandes: usize,
    largeur_cm: f64,
    (col, lig): (u32, u32),
    (n_col, n_lig): (u32, u32),
    cartouche: &Cartouche,
) -> Vec<Op> {
    let mut ops = Vec::new();
    let cm = 10.0 * MM;
    let haut = ((bande.y_haut_cm - bande.y_bas_cm) as f32) * cm;
    let larg = largeur_cm as f32 * cm;

    ops.push(Op::SaveGraphicsState);
    // on détoure à la zone utile : ce qui déborde appartient à la page voisine
    ops.push(Op::DrawRectangle {
        rectangle: Rect {
            x: Pt(MARGE),
            y: Pt(MARGE + CARTOUCHE),
            width: Pt(UTILE_L),
            height: Pt(UTILE_H),
            mode: Some(PaintMode::Clip),
            winding_order: Some(WindingOrder::NonZero),
        },
    });
    ops.push(Op::SetTransformationMatrix {
        matrix: CurTransMat::Translate(
            Pt(MARGE - col as f32 * UTILE_L),
            Pt(MARGE + CARTOUCHE - lig as f32 * UTILE_H),
        ),
    });

    // --- zone de recouvrement : elle déborde sur la partie déjà tissée ---
    let y_cord = ((bande.cordeau_cm - bande.y_bas_cm) as f32) * cm;
    if y_cord > 0.0 {
        ops.push(Op::SaveGraphicsState);
        plume(&mut ops, rvb(0.87, 0.83, 0.77), 0.3);
        let mut x = -y_cord;
        while x < larg {
            let y1 = if x < 0.0 { (-x).max(0.0) } else { 0.0 };
            let y2 = if x + y_cord > larg { y_cord.min(larg - x) } else { y_cord };
            ops.push(trait_(x.max(0.0), y1, (x + y_cord).min(larg), y2));
            x += 4.0 * MM;
        }
        ops.push(Op::RestoreGraphicsState);
    }

    // --- le tracé ---
    plume(&mut ops, gris(0.08), 0.35);
    for anneau in zones.iter().flat_map(Zone::anneaux) {
        let (bas, haut_y) = anneau.iter().fold((f64::MAX, f64::MIN), |(b, h), p| (b.min(p.y), h.max(p.y)));
        if haut_y < bande.y_bas_cm || bas > bande.y_haut_cm || anneau.is_empty() {
            continue; // l'anneau est entièrement hors de la bande
        }
        let points = anneau.iter().map(|p| pt(p.x as f32 * cm, (p.y - bande.y_bas_cm) as f32 * cm)).collect();
        ops.push(Op::DrawPolygon {
            polygon: Polygon {
                rings: vec![PolygonRing { points }],
                mode: PaintMode::Stroke,
                winding_order: WindingOrder::NonZero,
            },
        });
    }

    // --- la ligne de cordeau, repère maître du remontage ---
    plume(&mut ops, rvb(0.70, 0.33, 0.18), 0.8);
    tirets(&mut ops, &[6.0, 3.0]);
    ops.push(trait_(0.0, y_cord, larg, y_cord));
    tirets(&mut ops, &[]);

    // --- bord de l'ouvrage, pour poser la lisière ---
    plume(&mut ops, gris(0.55), 0.4);
    tirets(&mut ops, &[1.0, 2.0]);
    ops.push(trait_(0.0, 0.0, 0.0, haut));
    ops.push(trait_(larg, 0.0, larg, haut));
    tirets(&mut ops, &[]);

    ops.push(Op::RestoreGraphicsState);

    // --- repères de coupe et cartouche ---
    plume(&mut ops, gris(0.4), 0.25);
    for (cx, cy) in [
        (MARGE, MARGE + CARTOUCHE),
        (PAGE_L - MARGE, MARGE + CARTOUCHE),
        (MARGE, PAGE_H - MARGE),
        (PAGE_L - MARGE, PAGE_H - MARGE),
    ] {
        ops.push(trait_(cx - 3.0 * MM, cy, cx + 3.0 * MM, cy));
        ops.push(trait_(cx, cy - 3.0 * MM, cx, cy + 3.0 * MM));
    }

    ops.push(Op::SetFillColor { col: gris(0.3) });
    texte(
        &mut ops,
        MARGE,
        6.0 * MM,
        7.0,
        format!(
            "{} · niveau {} · bande {}/{} ({:.0}–{:.0} cm) · page {}/{} · MIROIR",
            cartouche.nom_modele,
            cartouche.niveau,
            bande.numero,
            total_bandes,
            bande.y_bas_cm,
            bande.y_haut_cm,
            lig * n_col + col + 1,
            n_col * n_lig,
        ),
    );

    // --- témoin d'échelle : si ce segment ne fait pas 100 mm, l'impression ment ---
    plume(&mut ops, gris(0.1), 0.5);
    let bx = PAGE_L - MARGE - TEMOIN_MM * MM;
    ops.push(trait_(bx, 6.5 * MM, bx + TEMOIN_MM * MM, 6.5 * MM));
    for t in 0..=10 {
        let x = bx + t as f32 * 10.0 * MM;
        let haut_graduation = if t % 5 == 0 { 2.0 } else { 1.0 };
        ops.push(trait_(x, 6.5 * MM, x, (6.5 + haut_graduation) * MM));
    }
    texte(&mut ops, PAGE_L - MARGE - CHASSE_TEMOIN * 6.0, 3.0 * MM, 6.0, "témoin 100 mm".into());

    ops
}

/// Toutes les pages, bande après bande, de bas en haut.
pub fn pages(zones: &[Zone], bandes: &[Bande], largeur_cm: f64, cartouche: &Cartouche) -> Vec<Vec<Op>> {
    let mut pages = Vec::new();
    for bande in bandes {
        let (n_col, n_lig) = grille(bande, largeur_cm);
        for lig in 0..n_lig {
            for col in 0..n_col {
                pages.push(page(
                    zones,
                    bande,
                    bandes.len(),
                    largeur_cm,
                    (col, lig),
                    (n_col, n_lig),
                    cartouche,
                ));
            }
        }
    }
    pages
}

/// Le calque imprimable, en octets PDF.
pub fn ecrire_pdf(zones: &[Zone], bandes: &[Bande], largeur_cm: f64, cartouche: &Cartouche) -> Vec<u8> {
    let mut doc = PdfDocument::new(&format!("Calque {} — niveau {}", cartouche.nom_modele, cartouche.niveau));
    let pages = pages(zones, bandes, largeur_cm, cartouche)
        .into_iter()
        .map(|ops| PdfPage::new(Mm(210.0), Mm(297.0), ops))
        .collect();
    doc.with_pages(pages).save(&PdfSaveOptions::default(), &mut Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bandes::{decouper, RECOUVREMENT_CM};
    use crate::redressement::Point as P;

    fn carre() -> Vec<Zone> {
        vec![Zone {
            ton: 0,
            aire_cm2: 100.0,
            perimetre_cm: 40.0,
            sommets: 4,
            contour_cm: vec![P::new(5.0, 5.0), P::new(15.0, 5.0), P::new(15.0, 15.0), P::new(5.0, 15.0)],
            trous_cm: vec![],
        }]
    }

    fn lignes(ops: &[Op]) -> Vec<(f32, f32, f32, f32)> {
        ops.iter()
            .filter_map(|op| match op {
                Op::DrawLine { line } if line.points.len() == 2 => {
                    let (a, b) = (line.points[0].p, line.points[1].p);
                    Some((a.x.0, a.y.0, b.x.0, b.y.0))
                }
                _ => None,
            })
            .collect()
    }

    const CARTOUCHE_TEST: Cartouche = Cartouche { nom_modele: "essai", niveau: "large" };

    #[test]
    fn soixante_par_cent_en_bandes_de_vingt() {
        // comme le prototype sur IMG_1217 : 20 pages A4
        let bandes = decouper(100.0, 20, RECOUVREMENT_CM);
        assert_eq!(paginer(&bandes, 60.0), vec![4, 4, 4, 4, 4]);
        let bandes = decouper(100.0, 40, RECOUVREMENT_CM);
        assert_eq!(paginer(&bandes, 60.0).iter().sum::<u32>(), 20);
    }

    #[test]
    fn chaque_page_porte_un_temoin_de_100_mm() {
        let bandes = decouper(50.0, 20, RECOUVREMENT_CM);
        let pages = pages(&carre(), &bandes, 30.0, &CARTOUCHE_TEST);
        assert_eq!(pages.len() as u32, paginer(&bandes, 30.0).iter().sum::<u32>());
        for ops in &pages {
            let temoin: Vec<_> = lignes(ops)
                .into_iter()
                .filter(|&(_, y1, _, y2)| y1 == y2 && (y1 - 6.5 * MM).abs() < 1e-3)
                .collect();
            assert_eq!(temoin.len(), 1);
            let (x1, _, x2, _) = temoin[0];
            assert!(((x2 - x1) / MM - 100.0).abs() < 1e-3, "{} mm", (x2 - x1) / MM);
            assert!((x2 - (PAGE_L - MARGE)).abs() < 1e-3, "le témoin s'arrête à la marge droite");
        }
    }

    #[test]
    fn le_cordeau_est_tirete_a_sa_hauteur_dans_la_bande() {
        let bandes = decouper(50.0, 20, RECOUVREMENT_CM);
        let ops =
            page(&carre(), &bandes[1], bandes.len(), 30.0, (0, 0), grille(&bandes[1], 30.0), &CARTOUCHE_TEST);
        // bande 2 : de 15 à 40 cm, cordeau à 20 cm, donc 5 cm au-dessus du bas
        let i = ops
            .iter()
            .position(|op| *op == Op::SetLineDashPattern { dash: LineDashPattern::new(0.0, &[6.0, 3.0]) });
        let Some(Op::DrawLine { line }) = ops.get(i.expect("un tireté de cordeau") + 1) else { panic!() };
        assert!((line.points[0].p.y.0 / MM - 50.0).abs() < 1e-3);
        assert!((line.points[1].p.x.0 / MM - 300.0).abs() < 1e-3, "toute la largeur de l'ouvrage");
    }

    #[test]
    fn le_pdf_s_ecrit() {
        let bandes = decouper(50.0, 40, RECOUVREMENT_CM);
        let pdf = ecrire_pdf(&carre(), &bandes, 30.0, &CARTOUCHE_TEST);
        assert!(pdf.starts_with(b"%PDF-"));
    }
}
