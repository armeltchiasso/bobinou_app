//! Bobinou — le métier, sans interface.
//!
//! Tout ce qui calcule vit ici et sert tel quel à Android et à iOS : les types
//! marqués `uniffi::Record` / `uniffi::Enum` et les fonctions `uniffi::export`
//! deviennent des classes Kotlin et des structs Swift.
//!
//! Le prototype Python (`../prototype`) reste la référence : chaque module porté
//! doit retrouver ses chiffres (`tests/references.rs`, sur les sorties de
//! `prototype/references.py`). Portés :
//!
//!   * `niveau`       — le curseur de détail et ses trois conséquences ;
//!   * `coins`        — les pièces repérées sur la photo, leurs coins proposés ;
//!   * `redressement` — la photo remise d'aplomb, à l'échelle de l'ouvrage ;
//!   * `tons`         — la réduction de palette, en Lab ;
//!   * `zones`        — les îlots sous l'aire minimale absorbés ;
//!   * `traces`       — vectorisation, simplification, miroir ;
//!   * `bandes`       — la découpe du calque en bandes avec cordeau ;
//!   * `pdf`          — le calque 1:1 imprimable, témoin de 100 mm compris ;
//!   * `calque`       — la chaîne complète, telle que l'interface l'appelle ;
//!   * `chiffrage`    — le poids de trame et de chaîne.

uniffi::setup_scaffolding!();

pub mod bandes;
pub mod calque;
pub mod chiffrage;
pub mod coins;
pub mod niveau;
pub mod pdf;
pub mod redressement;
pub mod tons;
pub mod traces;
pub mod zones;

pub use bandes::{decouper, recouvrement_cm, Bande, RECOUVREMENT_CM};
pub use calque::{agrandissement, calque_pdf, tracer_calque, Calque, ErreurCalque, Mesures, Ton};
pub use chiffrage::{chiffrer, contextures, Chiffrage, Contexture, ErreurChiffrage};
pub use coins::{trouver_pieces, Piece};
pub use niveau::{niveau, Detail, Niveau};
pub use redressement::Point;
pub use traces::Zone;
