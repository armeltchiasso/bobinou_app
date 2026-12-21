package app.bobinou.calque

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp
import app.bobinou.core.Calque
import app.bobinou.core.Point
import app.bobinou.ui.theme.Atelier

/**
 * Le calque tel qu'il sera imprimé : à l'envers, dans le repère du tissage (y = 0
 * en bas). Les zones sont teintées de leur ton pour qu'on s'y retrouve ; les
 * lignes de cordeau marquent les bandes.
 */
@Composable
fun ApercuCalque(calque: Calque, teintes: Boolean, modifier: Modifier = Modifier) {
    val couleurs = calque.tons.associate { it.numero to couleur(it.rvb) }
    Canvas(
        modifier
            .fillMaxWidth()
            .aspectRatio((calque.largeurCm / calque.hauteurCm).toFloat()),
    ) {
        val cm = size.width / calque.largeurCm.toFloat()
        fun ecran(p: Point) = Offset(p.x.toFloat() * cm, (calque.hauteurCm - p.y).toFloat() * cm)

        drawRect(Color.White)
        for (zone in calque.zones) {
            val chemin = Path().apply {
                fillType = PathFillType.EvenOdd
                for (anneau in listOf(zone.contourCm) + zone.trousCm) {
                    if (anneau.isEmpty()) continue
                    val premier = ecran(anneau.first())
                    moveTo(premier.x, premier.y)
                    anneau.drop(1).forEach { ecran(it).let { q -> lineTo(q.x, q.y) } }
                    close()
                }
            }
            if (teintes) {
                drawPath(chemin, (couleurs[zone.ton] ?: Color.LightGray).copy(alpha = 0.45f), style = Fill)
            }
            drawPath(chemin, Atelier.ink, style = Stroke(width = 1.dp.toPx()))
        }
        for (bande in calque.bandes.drop(1)) {
            val y = (calque.hauteurCm - bande.cordeauCm).toFloat() * cm
            drawLine(
                Atelier.accent, Offset(0f, y), Offset(size.width, y),
                strokeWidth = 1.5.dp.toPx(),
                pathEffect = PathEffect.dashPathEffect(floatArrayOf(12f, 6f)),
            )
        }
        drawRect(Atelier.border, style = Stroke(width = 1.dp.toPx()))
    }
}

/** `#RRVVBB` vers une couleur Compose. */
fun couleur(rvb: String): Color = Color(0xFF000000 or rvb.removePrefix("#").toLong(16))
