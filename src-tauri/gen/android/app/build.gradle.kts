import java.util.Properties
import java.net.HttpURLConnection
import java.net.URL

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

android {
    compileSdk = 36
    namespace = "com.xiaoshizi.bookkeeping"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "com.xiaoshizi.bookkeeping"
        minSdk = 24
        targetSdk = 36
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0")
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            isMinifyEnabled = true
            proguardFiles(
                *fileTree(".") { include("**/*.pro") }
                    .plus(getDefaultProguardFile("proguard-android-optimize.txt"))
                    .toList().toTypedArray()
            )
        }
    }
    kotlinOptions {
        jvmTarget = "1.8"
    }
    buildFeatures {
        buildConfig = true
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("com.google.android.material:material:1.12.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

val bundleModels = (findProperty("bundleModels") as? String)?.toBoolean() ?: true
val bundleAsrModels = (findProperty("bundleAsrModels") as? String)?.toBoolean() ?: false

val assetsModelsDir = file("src/main/assets/models")

fun downloadTo(url: String, target: File) {
    if (target.exists() && target.length() > 0) return
    target.parentFile?.mkdirs()
    val conn = (URL(url).openConnection() as HttpURLConnection).apply {
        connectTimeout = 15_000
        readTimeout = 60_000
        setRequestProperty("User-Agent", "xiaoshizi-bookkeeping/1.0")
    }
    conn.inputStream.use { input ->
        target.outputStream().use { out ->
            input.copyTo(out)
        }
    }
}

fun writeMarker(target: File) {
    if (target.exists()) return
    target.parentFile?.mkdirs()
    target.writeText("{}")
}

tasks.register("prepareBundledModels") {
    outputs.dir(assetsModelsDir)
    doLast {
        if (!bundleModels) return@doLast

        downloadTo(
            "https://huggingface.co/onnx-community/all-MiniLM-L6-v2-ONNX/resolve/main/onnx/model.onnx",
            file("src/main/assets/models/nlp/minilm-classifier.onnx"),
        )
        downloadTo(
            "https://huggingface.co/onnx-community/all-MiniLM-L6-v2-ONNX/resolve/main/onnx/model.onnx_data",
            file("src/main/assets/models/nlp/model.onnx_data"),
        )
        downloadTo(
            "https://huggingface.co/onnx-community/all-MiniLM-L6-v2-ONNX/resolve/main/tokenizer.json",
            file("src/main/assets/models/nlp/tokenizer.json"),
        )
        writeMarker(file("src/main/assets/models/nlp/.nlp_models_ready.json"))

        downloadTo(
            "https://raw.githubusercontent.com/zibo-chen/rust-paddle-ocr/next/models/PP-OCRv5_mobile_det.mnn",
            file("src/main/assets/models/ocr/PP-OCRv5_mobile_det.mnn"),
        )
        downloadTo(
            "https://raw.githubusercontent.com/zibo-chen/rust-paddle-ocr/next/models/PP-OCRv5_mobile_rec.mnn",
            file("src/main/assets/models/ocr/PP-OCRv5_mobile_rec.mnn"),
        )
        downloadTo(
            "https://raw.githubusercontent.com/zibo-chen/rust-paddle-ocr/next/models/ppocr_keys_v5.txt",
            file("src/main/assets/models/ocr/ppocr_keys_v5.txt"),
        )
        writeMarker(file("src/main/assets/models/ocr/.rust_ocr_ready.json"))

        if (bundleAsrModels) {
            writeMarker(file("src/main/assets/models/asr/.rust_asr_ready.json"))
        }
    }
}

tasks.named("preBuild").configure {
    dependsOn("prepareBundledModels")
}

apply(from = "tauri.build.gradle.kts")
