package com.xiaoshizi.bookkeeping

import android.os.Bundle
import androidx.activity.enableEdgeToEdge
import java.io.File

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    prepareBundledModels()
    super.onCreate(savedInstanceState)
  }

  private fun prepareBundledModels() {
    val modelsRoot = File(applicationContext.dataDir, "models")
    ensureModelDir("models/nlp", File(modelsRoot, "nlp"), ".nlp_models_ready.json")
    ensureModelDir("models/ocr", File(modelsRoot, "ocr"), ".rust_ocr_ready.json")
  }

  private fun ensureModelDir(assetDir: String, destDir: File, markerFileName: String) {
    val marker = File(destDir, markerFileName)
    if (marker.exists()) return
    if (destDir.exists()) {
      deleteRecursively(destDir)
    }
    copyAssetDir(assetDir, destDir)
    if (!marker.exists()) {
      marker.parentFile?.mkdirs()
      marker.writeText("{}")
    }
  }

  private fun deleteRecursively(target: File) {
    if (!target.exists()) return
    if (target.isDirectory) {
      target.listFiles()?.forEach { child ->
        deleteRecursively(child)
      }
    }
    target.delete()
  }

  private fun copyAssetDir(assetPath: String, destDir: File) {
    val children = assets.list(assetPath) ?: return
    if (children.isEmpty()) {
      copyAssetFile(assetPath, destDir)
      return
    }
    if (!destDir.exists()) destDir.mkdirs()
    for (child in children) {
      val childAssetPath = "$assetPath/$child"
      val grandChildren = assets.list(childAssetPath)
      if (grandChildren == null || grandChildren.isEmpty()) {
        copyAssetFile(childAssetPath, File(destDir, child))
      } else {
        copyAssetDir(childAssetPath, File(destDir, child))
      }
    }
  }

  private fun copyAssetFile(assetPath: String, destFile: File) {
    destFile.parentFile?.mkdirs()
    if (destFile.exists() && destFile.length() > 0) return
    assets.open(assetPath).use { input ->
      destFile.outputStream().use { out ->
        input.copyTo(out)
      }
    }
  }
}
