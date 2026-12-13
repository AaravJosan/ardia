pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "ArdiaRust"

include(":app")
include(":design")
include(":engine")
include(":ardia-mobile")
project(":ardia-mobile").projectDir = file("../../packages/mobile-core/android")
