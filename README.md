# bobinou_app

L'assistant de l'étudiant licier : du modèle photographié au calque imprimable, et
la laine qu'il faut pour le tisser.

| Dossier | Contenu |
| --- | --- |
| `docs/` | Décisions, réponses métier, plans d'étape |
| `design/` | Charte, jetons, inventaire des écrans |
| `prototype/` | Le prototype Python de l'étape 3, référence des chiffres |
| `core/` | Le cœur Rust, partagé entre Android et iOS |
| `android/` | L'app Android (Kotlin + Jetpack Compose) |

La stack et ce qui l'a décidée : [`docs/decisions.md`](docs/decisions.md).
Où on en est : [`docs/avancement.md`](docs/avancement.md).

## Outils

- Rust (rustup) avec les cibles `aarch64-linux-android`, `armv7-linux-androideabi`,
  `x86_64-linux-android`, et `cargo install cargo-ndk`
- JDK 17
- SDK Android : plateforme 35, NDK `27.2.12479018`

`android/local.properties` indique le SDK : `sdk.dir=/chemin/vers/Android/Sdk`.

## Compiler

```
cd core && cargo test
cd android && ./gradlew assembleDebug
```

Gradle compile le cœur pour chaque ABI (`cargoNdk`) et génère les liaisons Kotlin
(`uniffiBindings`) avant de compiler l'app : il n'y a rien à lancer à la main côté
Rust.
