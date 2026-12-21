#!/usr/bin/env python
"""
Fabrique les références que le cœur Rust doit retrouver.

Le cœur (`core/bobinou-core`) porte la chaîne de `calque.py` étape par étape. Chaque
étape portée est testée contre ce que le prototype sort sur les mêmes entrées : ce
script les produit, étape par étape, dans `core/bobinou-core/tests/references/`.

Une photo synthétique sert de cas commun : un modèle d'aplats (six tons, des
mouchetés, une forme trouée) photographié de biais sur un fond beige, avec le flou
d'un objectif. On connaît ses coins au pixel près, et elle tient dans le dépôt.

Une vraie photo s'ajoute de la même façon :

    python references.py --photo IMG_1217.jpeg --coins "..." \
        --largeur 60 --hauteur 100 --nom IMG_1217 --sortie ~/bobinou-references
    BOBINOU_REFERENCES=~/bobinou-references cargo test

Les vraies photos ne sont pas versionnées : elles restent dans un dossier à part.

Usage :
    python references.py                    # le cas synthétique
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import cv2
import numpy as np

import calque
import trouver_coins

GRAINES = 12
SORTIE = Path(__file__).resolve().parent.parent / "core/bobinou-core/tests/references"

# Six tons francs, dans l'esprit de la planche d'IMG_1217.
TONS_BGR = [
    (45, 14, 7),      # bleu nuit, le fond
    (131, 108, 162),  # vieux rose
    (103, 59, 159),   # lie-de-vin
    (173, 129, 106),  # bleu gris
    (143, 80, 72),    # indigo
    (200, 225, 235),  # écru
]


def modele_synthetique() -> np.ndarray:
    """Le modèle à plat, 450 × 750 px : ce qu'on photographie."""
    img = np.full((750, 450, 3), TONS_BGR[0], np.uint8)
    cv2.rectangle(img, (30, 30), (420, 240), TONS_BGR[1], -1)
    cv2.circle(img, (140, 135), 70, TONS_BGR[2], -1)
    cv2.circle(img, (140, 135), 28, TONS_BGR[5], -1)          # un trou dans le disque
    cv2.fillPoly(img, [np.array([[250, 60], [400, 90], [330, 220]])], TONS_BGR[3])
    cv2.ellipse(img, (225, 420), (180, 110), 15, 0, 360, TONS_BGR[4], -1)
    cv2.ellipse(img, (225, 420), (90, 45), 15, 0, 360, TONS_BGR[3], -1)
    cv2.rectangle(img, (40, 560), (200, 720), TONS_BGR[5], -1)
    cv2.fillPoly(img, [np.array([[240, 720], [420, 720], [330, 560]])], TONS_BGR[2])
    # mouchetés : ce que le nettoyage doit absorber selon le niveau
    rng = np.random.default_rng(20261221)
    for _ in range(40):
        x, y = rng.integers(10, 440), rng.integers(10, 740)
        r = int(rng.integers(1, 4))
        cv2.circle(img, (int(x), int(y)), r, TONS_BGR[int(rng.integers(0, 6))], -1)
    return img


def photographier(modele: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """Le modèle posé de biais sur un fond beige, avec le flou de l'objectif."""
    h, w = modele.shape[:2]
    coins = np.array([[118.0, 64.0], [571.0, 92.0], [598.0, 905.0], [77.0, 872.0]],
                     np.float32)
    source = np.array([[0, 0], [w - 1, 0], [w - 1, h - 1], [0, h - 1]], np.float32)
    M = cv2.getPerspectiveTransform(source, coins)
    photo = cv2.warpPerspective(modele, M, (680, 960), flags=cv2.INTER_LINEAR,
                                borderMode=cv2.BORDER_CONSTANT,
                                borderValue=(170, 196, 214))
    photo = cv2.GaussianBlur(photo, (3, 3), 0)
    return photo, coins


def feuille_de_calque() -> np.ndarray:
    """Une feuille claire, un peu de biais, sur une table sombre : le cas `--clair`."""
    photo = np.full((700, 520, 3), (52, 60, 71), np.uint8)
    coins = np.array([[96, 70], [430, 98], [452, 618], [64, 600]], np.int32)
    cv2.fillPoly(photo, [coins], (214, 226, 232))
    # le trait du lissier, qui ne doit pas trouer la feuille
    cv2.polylines(photo, [np.array([[150, 200], [300, 260], [380, 480]])], False,
                  (40, 40, 40), 2)
    return cv2.GaussianBlur(photo, (3, 3), 0)


def ecrire_png(chemin: Path, img: np.ndarray):
    cv2.imwrite(str(chemin), img, [cv2.IMWRITE_PNG_COMPRESSION, 9])


def references(photo: np.ndarray, coins: np.ndarray, largeur: float, hauteur: float,
               nom: str, sortie: Path = SORTIE, feuille: np.ndarray | None = None):
    dossier = sortie / nom
    dossier.mkdir(parents=True, exist_ok=True)
    ecrire_png(dossier / "photo.png", photo)

    rect = calque.redresser(photo, coins, largeur, hauteur)
    ecrire_png(dossier / "redresse.png", rect)

    def pieces(img, clair):
        return [{"aire": float(aire), "coins": quad.tolist(), "boite": list(boite)}
                for aire, quad, boite in trouver_coins.candidats(img, clair=clair)]

    resultat = {
        "largeur_cm": largeur,
        "hauteur_cm": hauteur,
        "coins": coins.tolist(),
        "coins_ordonnes": calque.ordonner_coins(coins).tolist(),
        "pieces": pieces(photo, False),
        "facteur_agrandissement": float(calque.facteur_agrandissement(coins, largeur,
                                                                      hauteur)),
        "niveaux": [],
    }

    if feuille is not None:
        ecrire_png(dossier / "feuille.png", feuille)
        resultat["pieces_claires"] = pieces(feuille, True)

    for niveau in calque.NIVEAUX:
        # chaque étape repart de la sortie Python de l'étape d'avant : un écart se lit
        # là où il naît, pas trois étapes plus loin
        labels, centres = calque.quantifier(rect, niveau.tons)
        ecrire_png(dossier / f"{niveau.nom}_tons.png", labels.astype(np.uint8))
        nets = calque.nettoyer(labels, niveau.aire_min_cm2 * calque.PX_PAR_CM ** 2)
        ecrire_png(dossier / f"{niveau.nom}_nets.png", nets.astype(np.uint8))
        zones = calque.vectoriser(nets, niveau)
        zones = [calque.Zone(z.ton, z.aire_cm2, z.perimetre_cm, z.sommets,
                             [(x, hauteur - y) for x, y in z.contour_cm],
                             [[(x, hauteur - y) for x, y in t] for t in z.trous_cm])
                 for z in zones]
        zones = calque.miroir(zones, largeur)
        bandes = calque.decouper(hauteur, niveau.pas_cm, calque.RECOUVREMENT_CM)
        info = calque.ecrire_pdf(dossier / f"{niveau.nom}.pdf", zones, bandes, largeur,
                                 niveau, nom)
        (dossier / f"{niveau.nom}.pdf").unlink()
        m = calque.mesurer(zones, nets, centres, niveau, bandes, info, largeur, hauteur)

        part_brute = [float((labels == t).sum()) / labels.size for t in range(niveau.tons)]
        resultat["niveaux"].append({
            "niveau": niveau.nom,
            "centres_lab": cv2.cvtColor(centres.reshape(-1, 1, 3), cv2.COLOR_BGR2LAB)
                              .reshape(-1, 3).tolist(),
            "centres_rvb": [[int(r), int(g), int(b)] for b, g, r in centres],
            "part_brute": part_brute,
            "zones": [{
                "ton": z.ton,
                "aire_cm2": z.aire_cm2,
                "perimetre_cm": z.perimetre_cm,
                "sommets": z.sommets,
                "trous": len(z.trous_cm),
                "contour_cm": z.contour_cm,
            } for z in zones],
            "mesures": m,
        })

    # Les k-moyennes partent au hasard : la chaîne complète ne retombe pas sur les
    # mêmes petits tons d'une graine à l'autre, chez le prototype lui-même. Le cœur
    # doit tomber dans la dispersion du prototype, pas sur un tirage particulier.
    for niveau, sortie in zip(calque.NIVEAUX, resultat["niveaux"]):
        tirages = []
        for graine in range(GRAINES):
            cv2.setRNGSeed(graine)
            labels, _ = calque.quantifier(rect, niveau.tons)
            nets = calque.nettoyer(labels, niveau.aire_min_cm2 * calque.PX_PAR_CM ** 2)
            zones = calque.vectoriser(nets, niveau)
            tirages.append((len(zones), sum(z.perimetre_cm for z in zones)))
        sortie["dispersion"] = {
            "graines": GRAINES,
            "zones": [min(t[0] for t in tirages), max(t[0] for t in tirages)],
            "longueur_tracee_cm": [min(t[1] for t in tirages), max(t[1] for t in tirages)],
        }

    def brut(o):
        if isinstance(o, np.integer):
            return int(o)
        if isinstance(o, np.floating):
            return float(o)
        raise TypeError(type(o))

    (dossier / "references.json").write_text(
        json.dumps(resultat, indent=1, ensure_ascii=False, default=brut), encoding="utf-8")
    print(f"{nom} : {dossier}")
    for n in resultat["niveaux"]:
        m = n["mesures"]
        print(f"  {n['niveau']:<6} zones {m['zones_fermees']:>4}  sommets "
              f"{m['sommets_total']:>5}  tracé {m['longueur_tracee_cm']:>8} cm  "
              f"pages {m['pages_a4']}  dispersion {n['dispersion']['zones']} zones, "
              f"{[round(v) for v in n['dispersion']['longueur_tracee_cm']]} cm")


def main():
    ap = argparse.ArgumentParser(description="Références du cœur Rust")
    ap.add_argument("--photo", type=Path)
    ap.add_argument("--coins", type=str)
    ap.add_argument("--largeur", type=float, default=30.0)
    ap.add_argument("--hauteur", type=float, default=50.0)
    ap.add_argument("--nom", type=str, default="synthetique")
    ap.add_argument("--sortie", type=Path, default=SORTIE,
                    help="hors dépôt pour une vraie photo : BOBINOU_REFERENCES=ce dossier cargo test")
    args = ap.parse_args()

    if args.photo:
        photo = cv2.imread(str(args.photo))
        if photo is None or not args.coins:
            raise SystemExit("photo illisible, ou --coins manquant")
        coins = np.array([[float(v) for v in p.split(",")] for p in args.coins.split()],
                         np.float32)
    else:
        photo, coins = photographier(modele_synthetique())
        feuille = feuille_de_calque()
    references(photo, coins, args.largeur, args.hauteur, args.nom, args.sortie,
               None if args.photo else feuille)


if __name__ == "__main__":
    main()
