// Checks that the uniffi Kotlin bindings of navi-srs build, export and run.
// It runs on the JVM with the library built for this machine, so it needs no
// Android emulator. `gradlew test` builds the library, generates the Kotlin
// into build/, and runs the tests.

plugins {
    kotlin("jvm") version "2.5.0"
}

repositories {
    mavenCentral()
}

dependencies {
    // The generated Kotlin loads the library through JNA; uniffi needs 5.12.0
    // or newer.
    implementation("net.java.dev.jna:jna:5.19.1")
    testImplementation(kotlin("test"))
}

val repoRoot: File = rootDir.resolve("../..").canonicalFile
val libraryDir: File = repoRoot.resolve("target/debug")
val generatedDir = layout.buildDirectory.dir("generated/uniffi")

val buildLibrary = tasks.register<Exec>("buildLibrary") {
    description = "Builds navi-srs-uniffi for this machine."
    workingDir = repoRoot
    commandLine("cargo", "build", "-p", "navi-srs-uniffi")
}

val generateBindings = tasks.register<Exec>("generateBindings") {
    description = "Generates the Kotlin bindings from the built library."
    dependsOn(buildLibrary)
    workingDir = repoRoot
    val library = libraryDir.resolve(System.mapLibraryName("navi_srs_uniffi"))
    // The library is the input: without it, Gradle would count the task up to
    // date and keep Kotlin generated from an older engine.
    inputs.file(library)
    outputs.dir(generatedDir)
    commandLine(
        "cargo", "run", "-p", "navi-srs-uniffi", "--bin", "uniffi-bindgen", "--",
        "generate", "--no-format", "--library", library.path,
        "--language", "kotlin", "--out-dir", generatedDir.get().asFile.path,
    )
}

kotlin.sourceSets.main {
    kotlin.srcDir(generateBindings)
}

tasks.test {
    useJUnitPlatform()
    // Where JNA finds navi_srs_uniffi.dll (libnavi_srs_uniffi.so on Linux).
    systemProperty("jna.library.path", libraryDir.path)
}
