package expo.modules.quicdrop

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.Settings

/**
 * "All files access", the permission a user can grant to apps that manage files.
 *
 * MediaStore publishing covers the common case, and the storage-access-framework picker allows
 * any folder without special rights. This exists for the people who want to type a path, the way
 * a terminal app does: with it granted, the engine can write straight into that folder, so a
 * transfer lands where it is meant to be instead of being moved there afterwards.
 */
object Storage {
  fun hasAllFilesAccess(context: Context): Boolean =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
      Environment.isExternalStorageManager()
    } else {
      // Below Android 11 the storage permission covers shared storage.
      context.checkSelfPermission(android.Manifest.permission.WRITE_EXTERNAL_STORAGE) ==
        android.content.pm.PackageManager.PERMISSION_GRANTED
    }

  /** Opens the system screen where the user grants all-files access for this app. */
  fun requestAllFilesAccess(context: Context) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) return
    val intent = Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION).apply {
      data = Uri.parse("package:${context.packageName}")
      addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }
    context.startActivity(intent)
  }
}
