plugins {
    id("com.android.application") version "9.3.1" apply false
    id("com.android.library") version "9.3.1" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.2.10" apply false
}

val buildRoot = providers.gradleProperty("ardiaBuildRoot").orElse("/tmp/ardia-8706/android-build").get()

allprojects {
    layout.buildDirectory.set(file("$buildRoot/${path.trimStart(':').ifEmpty { "root" }.replace(':', '-')}"))
}
