package expo.modules.quicdrop

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.Build
import android.os.IBinder
import android.util.Log
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit
import kotlin.math.roundToInt

/**
 * Keeps the process resident while a transfer is still moving and the app is in the background.
 *
 * Android freezes a plain backgrounded app, which stops QUIC streams mid-transfer. A data-sync
 * foreground service is the supported way to keep them going; the notification doubles as
 * progress reporting so the user never has to reopen the app to check. The engine stops this
 * service as soon as the last transfer ends, so nothing keeps running behind a closed app.
 *
 * The service only reports: the daemon owns every transfer and the loopback API is the only
 * channel it talks through.
 */
class QuicdropService : Service() {
  private var poller: ScheduledExecutorService? = null
  private var base: String? = null
  private var token: String? = null
  private var lastEventId = EVENT_ID

  /** Status per transfer id from the previous poll, so a finish is reported exactly once. */
  private val seen = HashMap<String, String>()

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    val addr = intent?.getStringExtra(EXTRA_ADDR)
    val secret = intent?.getStringExtra(EXTRA_TOKEN)
    if (addr.isNullOrEmpty() || secret.isNullOrEmpty()) {
      stopSelf()
      return START_NOT_STICKY
    }

    base = addr
    token = secret
    ensureChannels(this)
    promoteToForeground(notification("Transfer in progress"))
    startPolling()
    return START_NOT_STICKY
  }

  override fun onTaskRemoved(rootIntent: Intent?) {
    QuicdropEngine.shutdown(applicationContext)
    stopSelf()
    super.onTaskRemoved(rootIntent)
  }

  override fun onDestroy() {
    poller?.shutdownNow()
    poller = null
    stopForegroundCompat()
    super.onDestroy()
  }

  private fun startPolling() {
    if (poller != null) return
    val executor = Executors.newSingleThreadScheduledExecutor { runnable ->
      Thread(runnable, "quicdrop-notifications").apply { isDaemon = true }
    }
    poller = executor
    executor.scheduleWithFixedDelay(
      {
        try {
          refresh()
        } catch (_: Exception) {
          // A failed poll is not worth surfacing: the next one retries.
        }
      },
      1,
      POLL_SECONDS,
      TimeUnit.SECONDS,
    )
  }

  /** The launcher icon, so the notification matches the app in the app list. */
  private val largeIcon: Bitmap? by lazy {
    runCatching {
      val icon = packageManager.getApplicationIcon(packageName)
      Bitmap.createBitmap(LARGE_ICON_PX, LARGE_ICON_PX, Bitmap.Config.ARGB_8888).also { bitmap ->
        val canvas = Canvas(bitmap)
        icon.setBounds(0, 0, LARGE_ICON_PX, LARGE_ICON_PX)
        icon.draw(canvas)
      }
    }.getOrNull()
  }

  private fun refresh() {
    val base = base ?: return
    val token = token ?: return
    val transfers = JSONArray(get("$base/api/transfers", token) ?: return)

    val running = mutableListOf<JSONObject>()
    for (index in 0 until transfers.length()) {
      val transfer = transfers.optJSONObject(index) ?: continue
      val id = transfer.optString("id")
      val status = transfer.optString("status")
      val previous = seen[id]
      if (status == "active") {
        running += transfer
      } else if (previous == "active") {
        report(transfer)
      }
      seen[id] = status
    }
    if (seen.size > SEEN_LIMIT) {
      seen.keys.retainAll(running.map { it.optString("id") }.toSet())
    }

    val manager = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
    manager.notify(NOTIFICATION_ID, notification(summary(running)))

    if (running.isEmpty()) stopSelf()
  }

  private fun summary(running: List<JSONObject>): String {
    if (running.isEmpty()) return "Listening for nearby devices"
    if (running.size > 1) return "${running.size} transfers · ${percent(running)}"

    val transfer = running.first()
    val direction = if (transfer.optString("direction") == "in") "Receiving" else "Sending"
    val name = transfer.optJSONArray("files")?.optJSONObject(0)?.optString("name").orEmpty()
    val label = if (name.isEmpty()) "1 file" else name
    return "$direction $label · ${percent(running)}"
  }

  private fun percent(transfers: List<JSONObject>): String {
    var total = 0.0
    var moved = 0.0
    for (transfer in transfers) {
      total += transfer.optDouble("total_bytes", 0.0)
      moved += transfer.optDouble("transferred", 0.0)
    }
    if (total <= 0) return "0%"
    return "${((moved / total) * 100).roundToInt()}%"
  }

  private fun report(transfer: JSONObject) {
    val manager = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
    val direction = transfer.optString("direction")
    val name = transfer.optJSONArray("files")?.optJSONObject(0)?.optString("name").orEmpty()
    val label = if (name.isEmpty()) "a file" else name
    val peer = transfer.optString("peer_name").ifEmpty { "a device" }
    val status = transfer.optString("status")

    val text = when {
      status == "done" && direction == "in" -> "Received $label from $peer"
      status == "done" -> "Sent $label to $peer"
      direction == "in" -> "Could not receive $label from $peer"
      else -> "Could not send $label to $peer"
    }
    val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      Notification.Builder(this, CHANNEL_EVENTS)
    } else {
      @Suppress("DEPRECATION")
      Notification.Builder(this)
    }
    val notification = builder
      .setSmallIcon(R.drawable.ic_quicdrop_notification)
      .setLargeIcon(largeIcon)
      .setColor(NOTIFICATION_COLOR)
      .setContentTitle("QuicDrop")
      .setContentText(text)
      .setAutoCancel(true)
      .setContentIntent(openIntent(this))
      .build()
    manager.notify(++lastEventId, notification)
  }

  private fun notification(text: String): Notification {
    val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      Notification.Builder(this, CHANNEL_RUNNING)
    } else {
      @Suppress("DEPRECATION")
      Notification.Builder(this)
    }
    return builder
      .setSmallIcon(R.drawable.ic_quicdrop_notification)
      .setLargeIcon(largeIcon)
      .setColor(NOTIFICATION_COLOR)
      .setContentTitle("QuicDrop")
      .setContentText(text)
      .setOngoing(true)
      .setOnlyAlertOnce(true)
      .setShowWhen(false)
      .setContentIntent(openIntent(this))
      .build()
  }

  private fun promoteToForeground(notification: Notification) {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      startForeground(NOTIFICATION_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
    } else {
      startForeground(NOTIFICATION_ID, notification)
    }
  }

  private fun stopForegroundCompat() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
      stopForeground(STOP_FOREGROUND_REMOVE)
    } else {
      @Suppress("DEPRECATION")
      stopForeground(true)
    }
  }

  private fun get(url: String, token: String): String? {
    val connection = (URL(url).openConnection() as HttpURLConnection).apply {
      requestMethod = "GET"
      connectTimeout = TIMEOUT_MS
      readTimeout = TIMEOUT_MS
      setRequestProperty("authorization", "Bearer $token")
    }
    return try {
      if (connection.responseCode != 200) return null
      connection.inputStream.bufferedReader().use { it.readText() }
    } finally {
      connection.disconnect()
    }
  }

  companion object {
    private const val EXTRA_ADDR = "addr"
    private const val EXTRA_TOKEN = "token"
    private const val CHANNEL_RUNNING = "quicdrop_service"
    private const val CHANNEL_EVENTS = "quicdrop_transfers"
    private const val NOTIFICATION_ID = 7431
    private const val EVENT_ID = 7500
    private const val POLL_SECONDS = 2L
    private const val TIMEOUT_MS = 1500
    private const val SEEN_LIMIT = 200
    private const val NOTIFICATION_COLOR = 0xFF38C789.toInt()
    private const val LARGE_ICON_PX = 192

    fun openIntent(context: Context): PendingIntent? {
      val launch = context.packageManager.getLaunchIntentForPackage(context.packageName) ?: return null
      launch.flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED
      return PendingIntent.getActivity(
        context,
        0,
        launch,
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
      )
    }

    fun ensureChannels(context: Context) {
      if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
      val manager = context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
      val running = NotificationChannel(
        CHANNEL_RUNNING,
        "Transfers in progress",
        NotificationManager.IMPORTANCE_LOW,
      ).apply {
        description = "Shows what the app is transferring while it is in the background."
        setShowBadge(false)
      }
      val events = NotificationChannel(
        CHANNEL_EVENTS,
        "Finished transfers",
        NotificationManager.IMPORTANCE_DEFAULT,
      ).apply {
        description = "Tells you when a file finished sending or arriving."
      }
      manager.createNotificationChannel(running)
      manager.createNotificationChannel(events)
    }

    private const val TAG = "QuicDropService"

    /** Starts or refreshes the service; safe to call on every daemon start. */
    fun start(context: Context, addr: String, token: String) {
      val intent = Intent(context, QuicdropService::class.java)
        .putExtra(EXTRA_ADDR, addr)
        .putExtra(EXTRA_TOKEN, token)
      try {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
          context.startForegroundService(intent)
        } else {
          context.startService(intent)
        }
      } catch (error: Exception) {
        // Android 12+ can refuse a foreground service from the background. The daemon stays up
        // either way; the notification is only there to keep the process from being frozen.
        Log.w(TAG, "cannot keep a transfer running in the background", error)
      }
    }

    fun stop(context: Context) {
      context.stopService(Intent(context, QuicdropService::class.java))
    }
  }
}
