package expo.modules.quicdrop

import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.MediaStore
import java.io.File
import java.net.URLConnection

/**
 * Hands a finished download from the app sandbox to the shared Download folder.
 *
 * The daemon needs a real, resumable path, and on Android 10+ the only way to put a file
 * where a file manager and a USB cable can see it is MediaStore. So the engine writes into the
 * sandbox as usual and the app publishes the result here; the sandbox copy is dropped once the
 * shared one exists, so a transfer never occupies the space twice.
 */
object Downloads {
  private const val FOLDER = "QuicDrop"
  private const val RELATIVE_PATH = "Download/$FOLDER"

  fun mimeType(name: String): String =
    URLConnection.guessContentTypeFromName(name) ?: "application/octet-stream"

  /** Copies [path] into Download/QuicDrop under [name] and returns the content uri. */
  fun publish(context: Context, path: String, name: String): String {
    val source = File(path)
    if (!source.isFile) throw IllegalArgumentException("$name is not in the app folder")

    val resolver = context.contentResolver
    // A newer transfer with the same name replaces the older one, so the folder holds one
    // current copy of each file instead of MediaStore's "probe (1).bin".
    resolve(context, name)?.let { existing ->
      runCatching { resolver.delete(Uri.parse(existing), null, null) }
    }
    val collection = collectionUri()
    val values = ContentValues().apply {
      put(MediaStore.MediaColumns.DISPLAY_NAME, name)
      put(MediaStore.MediaColumns.MIME_TYPE, mimeType(name))
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
        put(MediaStore.MediaColumns.RELATIVE_PATH, RELATIVE_PATH)
        // Hidden from other apps until the copy is complete.
        put(MediaStore.MediaColumns.IS_PENDING, 1)
      }
    }

    val uri = resolver.insert(collection, values)
      ?: throw IllegalStateException("cannot create $name in $RELATIVE_PATH")
    try {
      resolver.openOutputStream(uri)?.use { output ->
        source.inputStream().use { input -> input.copyTo(output) }
      } ?: throw IllegalStateException("cannot write $name")

      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
        resolver.update(
          uri,
          ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) },
          null,
          null,
        )
      }
    } catch (error: Exception) {
      resolver.delete(uri, null, null)
      throw error
    }

    source.delete()
    return uri.toString()
  }

  /** Finds an already published file again, so the entry survives an app restart. */
  fun resolve(context: Context, name: String): String? {
    val resolver = context.contentResolver
    val projection = arrayOf(MediaStore.MediaColumns._ID)
    val selection = buildString {
      append(MediaStore.MediaColumns.DISPLAY_NAME)
      append("=?")
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
        append(" AND ")
        append(MediaStore.MediaColumns.RELATIVE_PATH)
        append(" LIKE ?")
      }
    }
    val args = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      arrayOf(name, "$RELATIVE_PATH%")
    } else {
      arrayOf(name)
    }
    val order = "${MediaStore.MediaColumns.DATE_ADDED} DESC"
    resolver.query(collectionUri(), projection, selection, args, order)?.use { cursor ->
      if (!cursor.moveToFirst()) return null
      val id = cursor.getLong(0)
      return Uri.withAppendedPath(collectionUri(), id.toString()).toString()
    }
    return null
  }

  fun share(context: Context, uri: String, name: String) {
    val send = Intent(Intent.ACTION_SEND).apply {
      type = mimeType(name)
      putExtra(Intent.EXTRA_STREAM, Uri.parse(uri))
      addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    val chooser = Intent.createChooser(send, name).apply {
      addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    context.startActivity(chooser)
  }

  private fun collectionUri(): Uri =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      MediaStore.Downloads.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)
    } else {
      MediaStore.Files.getContentUri("external")
    }
}
