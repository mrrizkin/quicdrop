package expo.modules.quicdrop

import android.app.Activity
import android.app.Application
import android.os.Bundle
import expo.modules.kotlin.exception.CodedException
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import org.json.JSONObject
import uniffi.qd_mobile.MobileConfig

class QuicdropStartFailed(message: String) : CodedException(message)

/**
 * Exposes the Rust daemon to JavaScript. The daemon itself is owned by [QuicdropEngine], which
 * keeps it alive for exactly as long as the app is visible or a transfer is running.
 */
class QuicdropModule : Module() {
  /** The activity callbacks arrive the moment the system pauses the app, unlike a JS event. */
  private val lifecycle = object : Application.ActivityLifecycleCallbacks {
    override fun onActivityResumed(activity: Activity) {
      QuicdropEngine.setVisible(activity.applicationContext, true)
    }

    override fun onActivityPaused(activity: Activity) {
      QuicdropEngine.setVisible(activity.applicationContext, false)
    }

    override fun onActivityCreated(activity: Activity, state: Bundle?) = Unit
    override fun onActivityStarted(activity: Activity) = Unit
    override fun onActivityStopped(activity: Activity) = Unit
    override fun onActivitySaveInstanceState(activity: Activity, state: Bundle) = Unit
    override fun onActivityDestroyed(activity: Activity) = Unit
  }

  private var watching = false

  private fun application(): Application? =
    appContext.reactContext?.applicationContext as? Application

  private fun watchActivities() {
    if (watching) return
    val app = application()
    if (app == null) return
    app.registerActivityLifecycleCallbacks(lifecycle)
    watching = true
  }

  override fun definition() = ModuleDefinition {
    Name("Quicdrop")

    AsyncFunction("start") { configJson: String ->
      val context = appContext.reactContext ?: throw QuicdropStartFailed("no app context")
      watchActivities()
      val json = JSONObject(configJson)
      val config = MobileConfig(
        outDir = json.getString("outDir"),
        name = json.optString("name", ""),
        policy = json.optString("policy", "ask"),
        configDir = json.optString("configDir").ifEmpty { null },
      )
      try {
        val (addr, token) = QuicdropEngine.start(context, config)
        JSONObject()
          .put("addr", addr)
          .put("token", token)
          .put("outDir", config.outDir)
          .toString()
      } catch (error: Exception) {
        throw QuicdropStartFailed(error.message ?: "cannot start the daemon")
      }
    }

    AsyncFunction("stop") {
      appContext.reactContext?.let { QuicdropEngine.shutdown(it) }
    }

    // Received files leave the sandbox through Download/QuicDrop; see Downloads.kt.
    AsyncFunction("publish") { path: String, name: String ->
      val context = appContext.reactContext ?: throw QuicdropStartFailed("no app context")
      Downloads.publish(context, path, name)
    }

    AsyncFunction("resolveDownload") { name: String ->
      val context = appContext.reactContext ?: return@AsyncFunction null
      Downloads.resolve(context, name)
    }

    AsyncFunction("shareDownload") { uri: String, name: String ->
      val context = appContext.reactContext ?: throw QuicdropStartFailed("no app context")
      Downloads.share(context, uri, name)
    }

    // Optional: writing straight into a folder the user types, instead of publishing afterwards.
    AsyncFunction("hasAllFilesAccess") {
      val context = appContext.reactContext ?: return@AsyncFunction false
      Storage.hasAllFilesAccess(context)
    }

    AsyncFunction("requestAllFilesAccess") {
      val context = appContext.reactContext ?: throw QuicdropStartFailed("no app context")
      Storage.requestAllFilesAccess(context)
    }

    OnDestroy {
      if (watching) {
        application()?.unregisterActivityLifecycleCallbacks(lifecycle)
        watching = false
      }
      appContext.reactContext?.let { QuicdropEngine.shutdown(it) }
    }
  }
}
