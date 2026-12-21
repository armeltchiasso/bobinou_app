plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "app.bobinou"
    compileSdk = 35
    ndkVersion = "27.2.12479018"

    defaultConfig {
        applicationId = "app.bobinou"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"

        // Les ABI pour lesquelles cargo-ndk compile le cœur ; JNA en apporte d'autres.
        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
    buildFeatures {
        compose = true
    }

    sourceSets["main"].apply {
        jniLibs.srcDir(layout.buildDirectory.dir("rust/jniLibs"))
        kotlin.srcDir(layout.buildDirectory.dir("generated/uniffi/kotlin"))
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.ui)
    implementation(libs.androidx.ui.tooling.preview)
    implementation(libs.androidx.material3)
    // Les liaisons UniFFI appellent la bibliothèque Rust par JNA.
    implementation("${libs.jna.get()}@aar")
    debugImplementation(libs.androidx.ui.tooling)
    testImplementation(libs.junit)
}

// --------------------------------------------------------------------------- //
// Le cœur Rust : compilé pour chaque ABI par cargo-ndk, liaisons Kotlin générées
// par UniFFI. Les deux tâches passent avant toute compilation Kotlin.
// --------------------------------------------------------------------------- //

val coreDir = rootDir.resolve("../core")
val cargoBin = File(System.getProperty("user.home"), ".cargo/bin")
val cargo = cargoBin.resolve("cargo").takeIf { it.exists() }?.path ?: "cargo"
val rustSources = fileTree(coreDir) {
    include("Cargo.toml", "Cargo.lock", "*/Cargo.toml", "*/uniffi.toml", "*/src/**")
}

val cargoNdk by tasks.registering(Exec::class) {
    description = "Compile bobinou-core en .so pour chaque ABI."
    val sortie = layout.buildDirectory.dir("rust/jniLibs")
    inputs.files(rustSources)
    outputs.dir(sortie)
    workingDir = coreDir
    environment("PATH", "${cargoBin.path}:${System.getenv("PATH")}")
    environment("ANDROID_NDK_HOME", android.ndkDirectory.path)
    // Toujours en release : le calque traite des images, une version debug serait
    // trop lente pour juger quoi que ce soit sur l'appareil.
    commandLine(
        cargo, "ndk",
        "-t", "arm64-v8a", "-t", "armeabi-v7a", "-t", "x86_64",
        "--platform", "26",
        "-o", sortie.get().asFile.path,
        "build", "--release", "-p", "bobinou-core",
    )
}

val uniffiBindings by tasks.registering(Exec::class) {
    description = "Génère les liaisons Kotlin de bobinou-core."
    val sortie = layout.buildDirectory.dir("generated/uniffi/kotlin")
    inputs.files(rustSources)
    outputs.dir(sortie)
    workingDir = coreDir
    environment("PATH", "${cargoBin.path}:${System.getenv("PATH")}")
    // Le mode bibliothèque lit les métadonnées dans une compilation hôte du cœur.
    commandLine(
        "sh", "-c",
        "$cargo build -p bobinou-core && " +
            "$cargo run -q -p uniffi-bindgen -- generate " +
            "--library target/debug/libbobinou_core.so " +
            "--language kotlin --no-format --out-dir '${sortie.get().asFile.path}'",
    )
}

tasks.named("preBuild") {
    dependsOn(cargoNdk, uniffiBindings)
}
