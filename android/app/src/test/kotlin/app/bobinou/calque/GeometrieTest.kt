package app.bobinou.calque

import androidx.compose.ui.geometry.Offset
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class GeometrieTest {

    private val carre = listOf(Offset(10f, 10f), Offset(110f, 10f), Offset(110f, 210f), Offset(10f, 210f))

    @Test
    fun le_doigt_saisit_le_coin_le_plus_proche() {
        assertEquals(2, Geometrie.coinSaisi(carre, Offset(100f, 200f), portee = 30f))
    }

    @Test
    fun trop_loin_on_ne_saisit_rien() {
        assertNull(Geometrie.coinSaisi(carre, Offset(60f, 110f), portee = 30f))
    }

    @Test
    fun un_coin_ne_sort_pas_de_la_photo() {
        val apres = Geometrie.deplacer(carre, 0, Offset(-50f, -50f), largeurPx = 200, hauteurPx = 300)
        assertEquals(Offset(0f, 0f), apres[0])
        assertEquals(carre[1], apres[1])
    }

    @Test
    fun la_hauteur_suit_le_rapport_des_cotes() {
        assertEquals(120.0, Geometrie.hauteurProposee(60.0, carre), 0.0)
    }

    @Test
    fun une_cote_s_ecrit_avec_une_virgule() {
        assertEquals(62.5, Geometrie.cote(" 62,5 ")!!, 0.0)
        assertNull(Geometrie.cote("0"))
        assertNull(Geometrie.cote("abc"))
    }
}
