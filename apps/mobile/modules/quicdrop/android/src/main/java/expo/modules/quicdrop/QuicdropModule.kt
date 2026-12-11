package expo.modules.quicdrop

import android.content.Context
import android.net.wifi.WifiManager
import expo.modules.kotlin.exception.CodedException
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import org.json.JSONObject
import uniffi.qd_mobile.MobileConfig
import uniffi.qd_mobile.start as startDaemon
import uniffi.qd_mobile.stop as stopDaemon

class QuicdropStartFailed(message: String) : CodedException(message)

/**
 * Owns the Rust daemon: mDNS needs a multicast lock, and the daemon must outlive a reload of
 * the JavaScript bundle. The app talks to it over loopback HTTP with the returned token.
 */
class QuicdropModule : Module() {
  private var multicastLock: WifiManager.MulticastLock? = null

  private fun acquireMulticastLock() {
    if (multicastLock != null) return
    val context: Context = appContext.reactContext ?: return
    val wifi = context.applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager ?: return
    multicastLock = wifi.createMulticastLock("quicdrop-mdns").apply {
      setReferenceCounted(false)
      acquire()
    }
  }

  private fun releaseMulticastLock() {
    multicastLock?.let { if (it.isHeld) it.release() }
    multicastLock = null
  }

  override fun definition() = ModuleDefinition {
    Name("Quicdrop")

    AsyncFunction("start") { configJson: String ->
      val json = JSONObject(configJson)
      acquireMulticastLock()
      val config = MobileConfig(
        outDir = json.getString("outDir"),
        name = json.optString("name", ""),
        policy = json.optString("policy", "ask"),
        configDir = json.optString("configDir").ifEmpty { null },
      )
      try {
        val daemon = startDaemon(config)
        appContext.reactContext?.let { context ->
          QuicdropService.start(context, "http://${daemon.addr}", daemon.token)
        }
        JSONObject()
          .put("addr", daemon.addr)
          .put("token", daemon.token)
          .put("outDir", config.outDir)
          .toString()
      } catch (error: Exception) {
        throw QuicdropStartFailed(error.message ?: "cannot start the daemon")
      }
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

    AsyncFunction("stop") {
      stopDaemon()
      releaseMulticastLock()
      appContext.reactContext?.let { QuicdropService.stop(it) }
    }

    OnDestroy {
      stopDaemon()
      releaseMulticastLock()
      appContext.reactContext?.let { QuicdropService.stop(it) }
    }
  }
}
