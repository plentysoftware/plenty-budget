import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import java.net.URI
import java.security.MessageDigest
import org.jetbrains.kotlin.gradle.tasks.KotlinCompile

plugins {
    alias(libs.plugins.android)
    alias(libs.plugins.kotlinSerialization)
}

fun hasSigningVars(): Boolean = listOf("SIGNING_KEY_ALIAS", "SIGNING_KEY_PASSWORD", "SIGNING_STORE_FILE", "SIGNING_STORE_PASSWORD")
    .all { providers.environmentVariable(it).orNull != null }

base {
    archivesName = "plenty-budget-${project.property("VERSION_CODE")}"
}

android {
    namespace = "org.plentysoftware.budget"
    compileSdk = libs.versions.app.build.compileSDKVersion.get().toInt()

    defaultConfig {
        applicationId = project.property("APP_ID").toString()
        minSdk = libs.versions.app.build.minimumSDK.get().toInt()
        targetSdk = libs.versions.app.build.targetSDK.get().toInt()
        versionName = project.property("VERSION_NAME").toString()
        versionCode = project.property("VERSION_CODE").toString().toInt()
    }

    signingConfigs {
        if (hasSigningVars()) {
            register("release") {
                keyAlias = providers.environmentVariable("SIGNING_KEY_ALIAS").get()
                keyPassword = providers.environmentVariable("SIGNING_KEY_PASSWORD").get()
                storeFile = file(providers.environmentVariable("SIGNING_STORE_FILE").get())
                storePassword = providers.environmentVariable("SIGNING_STORE_PASSWORD").get()
            }
        }
    }

    buildFeatures {
        viewBinding = true
        buildConfig = true
    }

    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            if (hasSigningVars()) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }

    flavorDimensions.add("variants")
    productFlavors {
        register("foss")
    }

    compileOptions {
        val javaVersion = JavaVersion.valueOf(libs.versions.app.build.javaVersion.get())
        sourceCompatibility = javaVersion
        targetCompatibility = javaVersion
    }

    tasks.withType<KotlinCompile> {
        compilerOptions.jvmTarget.set(JvmTarget.fromTarget(libs.versions.app.build.kotlinJVMTarget.get()))
    }

    dependenciesInfo {
        includeInApk = false
    }

    lint {
        checkReleaseBuilds = false
        abortOnError = false
    }
}

// The receipt reader's English language file (Tesseract "fast" data, Apache 2.0). It is fetched when the app is built,
// kept out of the repository, and checked against the pinned SHA-256 in gradle.properties (TESSDATA_SHA256).
val tessdataDir = layout.buildDirectory.dir("generated/tessdata")
val fetchTessdata = tasks.register("fetchTessdata") {
    val out = tessdataDir.map { it.file("tessdata/eng.traineddata").asFile }
    val expected = providers.gradleProperty("TESSDATA_SHA256").orElse("")
    outputs.file(out)
    doLast {
        val file = out.get()
        file.parentFile.mkdirs()
        val url = URI("https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/4.1.0/eng.traineddata").toURL()
        val bytes = url.openStream().use { it.readBytes() }
        val sha = MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }
        println("tessdata eng.traineddata sha256=$sha size=${bytes.size}")
        if (bytes.size < 1_000_000) throw GradleException("The language file download looks wrong (${bytes.size} bytes)")
        if (expected.get().isNotEmpty() && expected.get() != sha) throw GradleException("The language file does not match the pinned SHA-256 ($sha)")
        file.writeBytes(bytes)
    }
}
android.sourceSets.getByName("main").assets.directories.add(tessdataDir.get().asFile.path)
tasks.configureEach {
    if (name.startsWith("merge") && name.endsWith("Assets")) dependsOn(fetchTessdata)
}

dependencies {
    implementation(libs.fossify.commons)
    implementation("cz.adaptech.tesseract4android:tesseract4android:4.7.0")
    implementation(libs.kotlinx.serialization.json)
    implementation(libs.androidx.documentfile)
    implementation(libs.androidx.recyclerview)
    implementation(libs.androidx.work)
    testImplementation(libs.junit)
}
