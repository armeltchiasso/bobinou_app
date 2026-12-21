//! Bobinou — le métier, sans interface.
//!
//! Tout ce qui calcule vit ici et sert tel quel à Android et à iOS : les types
//! marqués `uniffi::Record` / `uniffi::Enum` et les fonctions `uniffi::export`
//! deviennent des classes Kotlin et des structs Swift.
//!
//! Le prototype Python (`../prototype`) reste la référence : chaque module porté
//! doit retrouver ses chiffres. Portés pour l'instant :
//!
//!   * `niveau`    — le curseur de détail et ses trois conséquences ;
//!   * `bandes`    — la découpe du calque en bandes avec cordeau ;
//!   * `chiffrage` — le poids de trame et de chaîne.
//!
//! Restent à porter : redressement, réduction de palette, zones, vectorisation,
//! miroir des tracés, PDF.

uniffi::setup_scaffolding!();

pub mod bandes;
pub mod chiffrage;
pub mod niveau;
pub mod pdf;
pub mod redressement;
pub mod tons;
pub mod traces;
pub mod zones;

pub use bandes::{decouper, recouvrement_cm, Bande, RECOUVREMENT_CM};
pub use chiffrage::{chiffrer, contextures, Chiffrage, Contexture, ErreurChiffrage};
pub use niveau::{niveau, Detail, Niveau};
