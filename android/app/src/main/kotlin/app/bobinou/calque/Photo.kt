package app.bobinou.calque

import android.content.ContentResolver
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import android.net.Uri
import android.provider.OpenableColumns
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream

/**
 * Le modèle photographié. Le cœur reçoit les octets en pleine définition : le
 * facteur d'agrandissement se mesure sur les vrais pixels de la photo. L'écran,
 * lui, n'affiche qu'un aperçu réduit.
 */
class Photo(
    val nom: String,
    val octets: ByteArray,
    val largeurPx: Int,
    val hauteurPx: Int,
    val apercu: ImageBitmap,
)

/** Côté le plus long de l'aperçu affiché. */
private const val APERCU_PX = 1600

suspend fun chargerPhoto(resolver: ContentResolver, uri: Uri): Photo = withContext(Dispatchers.IO) {
    val brut = resolver.openInputStream(uri)?.use { it.readBytes() }
        ?: error("photo illisible")
    val nom = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
        if (it.moveToFirst()) it.getString(0)?.substringBeforeLast('.') else null
    } ?: "modèle"

    // Un téléphone range souvent sa photo couchée et note le sens dans l'EXIF. Le
    // cœur ne lit pas l'EXIF : on remet la photo d'aplomb avant de la lui donner,
    // pour que les coins posés à l'écran soient ceux qu'il voit.
    val octets = when (val degres = rotationExif(brut)) {
        0 -> brut
        else -> {
            val bmp = BitmapFactory.decodeByteArray(brut, 0, brut.size)
            val tourne = Bitmap.createBitmap(
                bmp, 0, 0, bmp.width, bmp.height, Matrix().apply { postRotate(degres.toFloat()) }, true,
            )
            ByteArrayOutputStream().use {
                tourne.compress(Bitmap.CompressFormat.JPEG, 95, it)
                it.toByteArray()
            }
        }
    }

    val bornes = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(octets, 0, octets.size, bornes)
    val (l, h) = bornes.outWidth to bornes.outHeight
    var echantillon = 1
    while (maxOf(l, h) / (echantillon * 2) >= APERCU_PX) echantillon *= 2
    val apercu = BitmapFactory.decodeByteArray(
        octets, 0, octets.size, BitmapFactory.Options().apply { inSampleSize = echantillon },
    ) ?: error("photo illisible")

    Photo(nom, octets, l, h, apercu.asImageBitmap())
}

private fun rotationExif(octets: ByteArray): Int = try {
    when (ExifInterface(ByteArrayInputStream(octets)).getAttributeInt(
        ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL,
    )) {
        ExifInterface.ORIENTATION_ROTATE_90 -> 90
        ExifInterface.ORIENTATION_ROTATE_180 -> 180
        ExifInterface.ORIENTATION_ROTATE_270 -> 270
        else -> 0
    }
} catch (e: Exception) {
    0 // un PNG n'a pas d'EXIF
}
