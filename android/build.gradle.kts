// Moduł Androida dołączany do APK przez dx (makro `manganis::ffi` w src/android.rs):
// systemowe okno wyboru folderu i pliki w wybranym folderze.
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "pl.budzet.folder"
    compileSdk = 34
    defaultConfig {
        minSdk = 24
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}

// Wyciąganie adnotacji (dla bibliotek publikowanych) wymaga pobrania lint-gradle;
// moduł trafia tylko do tego APK i nie ma adnotacji, więc zamiast tego kroku
// powstaje pusty plik, którego oczekują dalsze kroki – budowanie zostaje bez sieci.
for (wariant in listOf("Debug", "Release")) {
    val pusty = tasks.register("pusteAdnotacje$wariant") {
        val plik = layout.buildDirectory.file(
            "intermediates/annotations_typedef_file/${wariant.lowercase()}/extract${wariant}Annotations/typedefs.txt"
        )
        outputs.file(plik)
        doLast { plik.get().asFile.apply { parentFile.mkdirs(); writeText("") } }
    }
    tasks.matching { it.name == "extract${wariant}Annotations" }.configureEach { enabled = false }
    tasks.matching { it.name == "sync${wariant}LibJars" }.configureEach { dependsOn(pusty) }
}
