package expo.modules.quicdrop

import android.content.Context
import android.net.wifi.WifiManager
import org.json.JSONArray
import java.net.HttpURLConnection
import java.net.URL
import uniffi.qd_mobile.MobileConfig
import uniffi.qd_mobile.start as startDaemon
import uniffi.qd_mobile.stop as stopDaemon

/**
 * Owns the daemon and what it is allowed to do in the background.
 *
 * Discovery runs on a multicast socket that only listens while the app is on screen. When the
 * app leaves the screen, the daemon is asked whether anything is still moving and only then is
 * a data-sync service started to keep the transfer going. A closed app therefore stops
 * listening: nothing restarts the daemon once the process goes.
 */
internal object QuicdropEngine {
  private var lock: WifiManager.MulticastLock? = null
  private var addr: String? = null
  private var token: String? = null
  private var visible = false

  /** Starts the daemon, or returns the one already running. */
  @Synchronized
  fun start(context: Context, config: MobileConfig): Pair<String, String> {
    val daemon = startDaemon(config)
    addr = daemon.addr
    token = daemon.token
    visible = true
    acquire(context)
    QuicdropService.stop(context.applicationContext)
    return daemon.addr to daemon.token
  }

  /** Called from the activity lifecycle, so visibility does not depend on the JavaScript thread. */
  @Synchronized
  fun setVisible(context: Context, value: Boolean) {
    visible = value
    val app = context.applicationContext
    if (addr == null || token == null) return
    if (value) {
      acquire(app)
      QuicdropService.stop(app)
    } else {
      release()
      Thread({ keepTransferAlive(app) }, "quicdrop-engine").start()
    }
  }

  @Synchronized
  fun shutdown(context: Context) {
    QuicdropService.stop(context.applicationContext)
    stopDaemon()
    release()
    addr = null
    token = null
  }

  private fun keepTransferAlive(context: Context) {
    val current = synchronized(this) {
      val host = addr
      val secret = token
      if (visible || host == null || secret == null) return
      host to secret
    }
    if ((moving(current.first, current.second) ?: 0) <= 0) return
    synchronized(this) {
      if (visible || addr != current.first) return
    }
    QuicdropService.start(context, "http://${current.first}", current.second)
  }

  /** Transfers still moving, as the daemon reports them; null when it cannot be asked. */
  private fun moving(addr: String, token: String): Int? {
    return try {
      val connection = (URL("http://$addr/api/transfers").openConnection() as HttpURLConnection).apply {
        requestMethod = "GET"
        connectTimeout = 1500
        readTimeout = 1500
        setRequestProperty("authorization", "Bearer $token")
      }
      try {
        if (connection.responseCode != 200) return null
        val transfers = JSONArray(connection.inputStream.bufferedReader().use { it.readText() })
        (0 until transfers.length()).count { transfers.optJSONObject(it)?.optString("status") == "active" }
      } finally {
        connection.disconnect()
      }
    } catch (_: Exception) {
      null
    }
  }

  private fun acquire(context: Context) {
    if (lock != null) return
    val wifi = context.applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager ?: return
    lock = wifi.createMulticastLock("quicdrop-mdns").apply {
      setReferenceCounted(false)
      acquire()
    }
  }

  private fun release() {
    lock?.let { if (it.isHeld) it.release() }
    lock = null
  }
}
