plugins {
    id("com.android.library")
}

val phoneNative = projectDir.resolve("../../../packages/phone")
val phoneMain = phoneNative.resolve("android/src/main")

abstract class SharePageEngine : DefaultTask() {
    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val source: DirectoryProperty

    @get:OutputDirectory
    abstract val destination: DirectoryProperty

    @get:Inject
    abstract val files: FileSystemOperations

    @TaskAction
    fun share() {
        files.sync {
            from(source) {
                include("browser/**", "browsing/**", "phone/PageGestures.kt", "phone/MotionPlan.kt")
            }
            into(destination.dir("com/ardia"))
        }
    }
}

val sharePageEngine = tasks.register<SharePageEngine>("sharePageEngine") {
    source.set(phoneMain.resolve("java/com/ardia"))
    destination.set(layout.buildDirectory.dir("shared/java"))
}

android {
    namespace = "com.ardia.browser"
    compileSdk = 37
    defaultConfig {
        minSdk = 29
        consumerProguardFiles("consumer-rules.pro")
    }
    sourceSets {
        getByName("main") {
            res.directories.add(phoneMain.resolve("res").path)
            assets.directories.add(phoneMain.resolve("assets").path)
            assets.directories.add(phoneNative.resolve("ios/ArdiaKit/Sources/ArdiaShared/Scripts/PageMedia").path)
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    lint {
        abortOnError = false
        checkReleaseBuilds = false
    }
}

androidComponents {
    onVariants { variant ->
        variant.sources.java?.addGeneratedSourceDirectory(sharePageEngine, SharePageEngine::destination)
    }
}

dependencies {
    implementation("androidx.annotation:annotation:1.9.1")
    implementation("androidx.activity:activity:1.13.0")
    implementation("androidx.core:core:1.16.0")
    api("androidx.webkit:webkit:1.18.0")
    implementation("androidx.media3:media3-session:1.9.1")
    implementation("androidx.media3:media3-common:1.9.1")
    implementation("com.squareup.okhttp3:okhttp:4.12.0")
    implementation("androidx.browser:browser:1.10.0")
    api("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.10.2")
    compileOnly("com.google.guava:guava:33.3.1-android")
}
