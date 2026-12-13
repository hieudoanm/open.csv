import org.jetbrains.intellij.platform.gradle.IntelliJPlatformType

plugins {
    kotlin("jvm") version "2.5.0"
    id("org.jetbrains.intellij.platform") version "2.20.1"
    id("org.jetbrains.kotlinx.kover") version "0.9.11"
}

group = "io.github.hieudoanm.opencsv.idea"
version = "0.0.1"

repositories {
    mavenCentral()
    intellijPlatform {
        defaultRepositories()
    }
}

kotlin {
    jvmToolchain(21)
}

dependencies {
    intellijPlatform {
        create(IntelliJPlatformType.IntellijIdeaCommunity, "2024.3")
    }
    testImplementation("junit:junit:4.13.2")
}

tasks.test {
    useJUnit()
}

// Coverage is gated on the pure-Kotlin helpers (argument building, file
// detection); the IDE-bound settings/actions classes require the IDE test
// framework and are excluded from the gate.
kover {
    reports {
        filters {
            excludes {
                classes(
                    "com.opencsv.idea.OpenCsvSettings*",
                    "com.opencsv.idea.actions.*",
                )
            }
        }
        verify {
            rule {
                minBound(80, coverageUnits = kotlinx.kover.gradle.plugin.dsl.CoverageUnit.LINE)
                minBound(80, coverageUnits = kotlinx.kover.gradle.plugin.dsl.CoverageUnit.BRANCH)
            }
        }
    }
}

intellijPlatform {
    pluginConfiguration {
        id = "io.github.hieudoanm.opencsv.idea"
        name = "OpenCSV — CSV & SQLite Toolkit"
        version = "0.0.1"
        description = """
            Inspect, query and convert CSV/TSV files and SQLite databases with
            the `open-csv` CLI: `open-csv csv inspect|stats|to-sqlite` and
            `open-csv sqlite tables|schema|query|export`. The CLI path is
            configurable in Settings → Tools → OpenCSV.
        """.trimIndent()
        vendor {
            name = "hieudoanm"
        }
    }
}
