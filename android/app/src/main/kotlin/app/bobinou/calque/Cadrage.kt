package app.bobinou.calque

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import app.bobinou.ui.theme.Atelier

/**
 * La photo et ses quatre poignées de perspective. Les coins sont en pixels de la
 * photo ; l'aperçu affiché est réduit, on convertit à chaque geste.
 */
@Composable
fun Cadrage(photo: Photo, coins: List<Offset>, onCoins: (List<Offset>) -> Unit, modifier: Modifier = Modifier) {
    val coinsActuels by rememberUpdatedState(coins)
    val onCoinsActuel by rememberUpdatedState(onCoins)
    val portee = with(LocalDensity.current) { 32.dp.toPx() }
    val rayon = with(LocalDensity.current) { 11.dp.toPx() }

    Canvas(
        modifier
            .fillMaxWidth()
            .aspectRatio(photo.largeurPx.toFloat() / photo.hauteurPx)
            .pointerInput(photo) {
                var saisi: Int? = null
                detectDragGestures(
                    onDragStart = { doigt ->
                        val echelle = size.width.toFloat() / photo.largeurPx
                        saisi = Geometrie.coinSaisi(
                            coinsActuels.map { it * echelle }, doigt, portee,
                        )
                    },
                    onDragEnd = { saisi = null },
                    onDragCancel = { saisi = null },
                    onDrag = { change, delta ->
                        val i = saisi ?: return@detectDragGestures
                        change.consume()
                        val echelle = size.width.toFloat() / photo.largeurPx
                        onCoinsActuel(
                            Geometrie.deplacer(coinsActuels, i, delta / echelle, photo.largeurPx, photo.hauteurPx),
                        )
                    },
                )
            },
    ) {
        val echelle = size.width / photo.largeurPx
        drawImage(photo.apercu, dstSize = IntSize(size.width.toInt(), size.height.toInt()))
        val ecran = coins.map { it * echelle }
        val contour = Path().apply {
            moveTo(ecran[0].x, ecran[0].y)
            ecran.drop(1).forEach { lineTo(it.x, it.y) }
            close()
        }
        drawPath(contour, Color.White, style = Stroke(width = 5.dp.toPx()))
        drawPath(contour, Atelier.accent, style = Stroke(width = 2.5.dp.toPx()))
        ecran.forEach {
            drawCircle(Color.White, rayon + 2.dp.toPx(), it)
            drawCircle(Atelier.accent, rayon, it)
        }
    }
}
