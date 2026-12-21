package app.bobinou.calque

import androidx.compose.ui.geometry.Offset
import kotlin.math.roundToInt

/**
 * La géométrie de l'écran, sans Compose ni cœur Rust : de quoi la tester sur la JVM.
 * Les coins sont en pixels de la photo, l'écran en pixels d'affichage.
 */
object Geometrie {

    /** Le coin le plus proche du doigt, s'il est à portée. */
    fun coinSaisi(coins: List<Offset>, doigt: Offset, portee: Float): Int? =
        coins.indices
            .minByOrNull { (coins[it] - doigt).getDistance() }
            ?.takeIf { (coins[it] - doigt).getDistance() <= portee }

    /** Déplace un coin, sans le laisser sortir de la photo. */
    fun deplacer(coins: List<Offset>, i: Int, delta: Offset, largeurPx: Int, hauteurPx: Int): List<Offset> =
        coins.toMutableList().also {
            val p = it[i] + delta
            it[i] = Offset(p.x.coerceIn(0f, largeurPx - 1f), p.y.coerceIn(0f, hauteurPx - 1f))
        }

    /** Quand rien n'est trouvé : un cadre à 10 % des bords, à ajuster à la main. */
    fun coinsParDefaut(largeurPx: Int, hauteurPx: Int): List<Offset> {
        val (l, h) = largeurPx.toFloat() to hauteurPx.toFloat()
        return listOf(
            Offset(0.1f * l, 0.1f * h),
            Offset(0.9f * l, 0.1f * h),
            Offset(0.9f * l, 0.9f * h),
            Offset(0.1f * l, 0.9f * h),
        )
    }

    /**
     * Une hauteur plausible à partir de la largeur et des coins (HG, HD, BD, BG) :
     * le rapport des côtés photographiés. Une proposition — la perspective le
     * fausse, et seules les cotes relevées au mètre font foi.
     */
    fun hauteurProposee(largeurCm: Double, coins: List<Offset>): Double {
        val larg = ((coins[1] - coins[0]).getDistance() + (coins[2] - coins[3]).getDistance()) / 2
        val haut = ((coins[3] - coins[0]).getDistance() + (coins[2] - coins[1]).getDistance()) / 2
        if (larg <= 0f) return largeurCm
        return (largeurCm * haut / larg).roundToInt().toDouble()
    }

    /** Un nombre tapé à la française ou à l'anglaise. */
    fun cote(texte: String): Double? = texte.trim().replace(',', '.').toDoubleOrNull()?.takeIf { it > 0 }
}
