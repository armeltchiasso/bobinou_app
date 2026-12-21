# Avancement — 2026-12-21

Où en est Bobinou, ce qui est vérifié, ce qui ne l'est pas, et ce qui attend.

**En une phrase.** La chaîne photo → calque tourne de bout en bout dans l'app
Android, sur un cœur Rust qui retrouve les chiffres du prototype. Mais le verdict
de l'étape 3 n'est pas rendu : le test papier avec Justine n'a pas eu lieu.
Le développement a donc pris de l'avance sur la preuve qu'il devait attendre.

## Où on en est

| Chantier | État | Où |
| --- | --- | --- |
| Design (charte, jetons, écrans F1–F3) | Fait, trois écrans révisés par le métier | `design/`, `docs/decisions.md` |
| Étape 3 — prototype Python | Fait : calque, comparaison au fait main, sensibilité | `prototype/`, `docs/etape-3-*.md` |
| Étape 3 — verdict | **Pas rendu** : test papier, cotes réelles, 3 ouvrages | `docs/etape-3-prouver-le-calque.md` § 3–4 |
| Stack | Décidée : cœur Rust, Compose puis SwiftUI, UniFFI | `docs/decisions.md` |
| Socle Android | Fusionné (PR #2) | `android/`, `core/` |
| Cœur — chaîne du calque | Porté, testé contre le prototype (PR #3) | `core/bobinou-core/src/` |
| Écran Calque Android (F1) | Branché sur le cœur, **jamais lancé sur un appareil** | `android/.../calque/` |
| F2 (palette, zones numérotées), F3 (kilotage) | Pas commencé dans l'app ; le chiffrage du cœur existe | — |
| iOS | Pas commencé | — |

## Le cœur Rust

Chaque étape de `calque.py` est un module, et chaque module est testé contre la
sortie Python de l'étape d'avant (`core/bobinou-core/tests/references.rs`).

| Étape | Module | Écart au prototype |
| --- | --- | --- |
| Cadrage (`trouver_coins.py`) | `coins` | même nombre de pièces, coins à ≤ 3 px |
| Redressement | `redressement` | < 0,5 niveau en moyenne par pixel |
| Palette en Lab | `tons` | tons qui comptent à < 6 en RVB, parts à < 0,5 pt |
| Nettoyage des mouchetés | `zones` | identique au pixel près |
| Vectorisation, miroir | `traces` | mêmes zones ; sommets 540/545, 241/241, 128/128 |
| PDF en bandes | `pdf` | même pagination ; cordeau, recouvrement, témoin 100 mm |
| Chaîne complète | `calque` | dans la dispersion du prototype (voir plus bas) |

**La chaîne complète se juge sur une plage, pas un chiffre.** Les k-moyennes partent
au hasard, et le prototype lui-même varie d'une graine à l'autre : de 13 à 20 zones
et de 1 072 à 1 598 cm de tracé en `fin`, de 10 à 14 zones en `moyen`. `large` est
stable (9 zones, 804 cm) et le cœur le retrouve exactement. C'est un argument de
plus pour démarrer le curseur à `moyen` ou `large` : `fin` n'est pas seulement
fragmenté, il n'est pas reproductible.

Deux écarts au plan de la stack :

- **Pas de `vtracer`.** Il refait sa propre réduction de couleurs et rend des courbes ;
  on ne retrouvait pas les chiffres du prototype. Le suivi de bord est celui
  d'OpenCV (`imageproc::contours`), la simplification passe par `geo`.
- **`printpdf`** plutôt que `krilla` : les polices standard du PDF y sont intégrées,
  rien à embarquer dans l'APK.

## L'écran Calque

Le parcours F1 tient en trois temps :

1. **Choix** de la photo, avec un mode « feuille claire sur fond sombre » pour
   photographier un calque fait main.
2. **Cadrage** : le cœur propose les coins de la pièce, l'étudiant les fait glisser ;
   les cotes sont à saisir (une hauteur est proposée d'après la photo) ; au-delà d'un
   agrandissement ×10, l'écran prévient que le tracé va se fragmenter (Galice p. 177).
3. **Calque** : le curseur de détail, l'aperçu à l'envers avec ses lignes de cordeau,
   les mesures, les tons, la laine, et l'export du PDF.

Ce que l'écran ne fait pas encore : la retouche (crayon, gomme), la numérotation des
zones, l'enregistrement du projet. Rien n'est conservé à la fermeture.

## Vérifié, et pas vérifié

Vérifié sur cette machine :

- `cargo test` (27 tests unitaires, 7 tests de référence), `cargo clippy -D warnings`
- `./gradlew assembleDebug` et les tests JVM de l'écran (géométrie des poignées)
- un PDF généré, ouvert et regardé : miroir, cordeau, bord, cartouche, témoin

**Pas vérifié :**

- **L'app n'a tourné sur aucun appareil.** Pas d'émulateur ici (ni image système ni
  KVM). Le temps de calcul sur téléphone, la mémoire avec une photo de 12 Mpx, le
  sélecteur de photo et l'export PDF restent à essayer en vrai.
- **Aucune vraie photo dans les tests.** IMG_1215 et IMG_1217 sont restées sous
  Windows. Les références viennent d'une photo synthétique ; les vraies s'ajoutent
  hors dépôt (`prototype/README.md`, « Les références du cœur Rust »).
- **Aucune impression.** Le témoin de 100 mm est juste dans le fichier ; personne ne
  l'a mesuré sur papier.

## Ce qui attend

Dans l'ordre où ça débloque le reste :

1. **Le test papier avec Justine** (étape 3, § 3). C'est lui qui dit si tout ce qui
   précède sert. L'app sait maintenant produire les deux bandes à imprimer.
2. **Les cotes réelles** d'IMG_1217 : le 60 × 100 cm est déduit du rapport de la
   photo, et toutes les surfaces en dépendent.
3. **Lancer l'app sur un téléphone** avec IMG_1217 et comparer à ce que sort le
   prototype sur la même photo.
4. **Les photos de référence** dans les tests du cœur, dès qu'elles sont transmises.
5. **Les 3 ouvrages avec leur matière**, pour l'écart entre poids prédit et réel.
6. Ensuite seulement : retouche F1, puis F2 et F3 dans l'app, puis iOS.
