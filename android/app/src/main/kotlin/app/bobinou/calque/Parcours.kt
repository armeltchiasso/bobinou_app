package app.bobinou.calque

import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.bobinou.core.Calque
import app.bobinou.core.Detail
import app.bobinou.core.ErreurCalque
import app.bobinou.core.ErreurChiffrage
import app.bobinou.core.Piece
import app.bobinou.core.Point
import app.bobinou.core.agrandissement
import app.bobinou.core.calquePdf
import app.bobinou.core.chiffrer
import app.bobinou.core.niveau
import app.bobinou.core.tracerCalque
import app.bobinou.core.trouverPieces
import app.bobinou.ui.theme.Atelier
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.util.Locale

/**
 * F1, du modèle au calque : choisir la photo, poser les coins, tracer, exporter.
 * Tout le calcul est dans le cœur Rust ; l'écran ne fait que l'appeler hors du
 * fil principal et montrer ce qu'il rend.
 */
@Composable
fun Parcours() {
    val contexte = LocalContext.current
    val portee = rememberCoroutineScope()

    var photo by remember { mutableStateOf<Photo?>(null) }
    var clair by remember { mutableStateOf(false) }
    var pieces by remember { mutableStateOf<List<Piece>>(emptyList()) }
    var coins by remember { mutableStateOf<List<Offset>>(emptyList()) }
    var largeur by remember { mutableStateOf("60") }
    var hauteur by remember { mutableStateOf("100") }
    var detail by remember { mutableStateOf(Detail.MOYEN) }
    // un tracé par niveau : changer le curseur et revenir ne recalcule pas
    val traces = remember { mutableStateMapOf<Detail, Calque>() }
    var enCours by remember { mutableStateOf<String?>(null) }
    var erreur by remember { mutableStateOf<String?>(null) }
    var etape by remember { mutableStateOf(Etape.Choix) }

    fun echec(e: Exception) {
        erreur = when (e) {
            is ErreurCalque.PhotoIllisible -> "Photo illisible : ${e.detail}"
            is ErreurCalque.CotesInvalides -> "Indique des cotes positives."
            is ErreurCalque.CoinsInvalides -> "Les quatre coins doivent former un quadrilatère."
            else -> e.message ?: e.toString()
        }
        enCours = null
    }

    fun chercherPieces(p: Photo) {
        enCours = "Je cherche la pièce sur la photo…"
        portee.launch {
            try {
                val trouvees = withContext(Dispatchers.Default) { trouverPieces(p.octets, clair) }
                pieces = trouvees
                coins = trouvees.firstOrNull()?.coins?.map { Offset(it.x.toFloat(), it.y.toFloat()) }
                    ?: Geometrie.coinsParDefaut(p.largeurPx, p.hauteurPx)
                Geometrie.cote(largeur)?.let { hauteur = cm(Geometrie.hauteurProposee(it, coins)) }
                enCours = null
            } catch (e: Exception) {
                echec(e)
            }
        }
    }

    val choisir = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        erreur = null
        traces.clear()
        enCours = "J'ouvre la photo…"
        portee.launch {
            try {
                val p = chargerPhoto(contexte.contentResolver, uri)
                photo = p
                etape = Etape.Cadrage
                chercherPieces(p)
            } catch (e: Exception) {
                echec(e)
            }
        }
    }

    val exporter = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/pdf")) { uri ->
        val calque = traces[detail]
        val p = photo
        if (uri == null || calque == null || p == null) return@rememberLauncherForActivityResult
        enCours = "J'écris le PDF…"
        portee.launch {
            try {
                withContext(Dispatchers.IO) {
                    val pdf = calquePdf(calque, p.nom)
                    contexte.contentResolver.openOutputStream(uri)?.use { it.write(pdf) }
                }
                enCours = null
            } catch (e: Exception) {
                echec(e)
            }
        }
    }

    fun tracer() {
        val p = photo ?: return
        val l = Geometrie.cote(largeur)
        val h = Geometrie.cote(hauteur)
        if (l == null || h == null) {
            erreur = "Indique des cotes positives."
            return
        }
        erreur = null
        etape = Etape.Calque
        if (traces[detail] != null) return
        enCours = "Je trace le calque…"
        val d = detail
        val points = coins.map { Point(it.x.toDouble(), it.y.toDouble()) }
        portee.launch {
            try {
                traces[d] = withContext(Dispatchers.Default) { tracerCalque(p.octets, points, l, h, d) }
                enCours = null
            } catch (e: Exception) {
                echec(e)
            }
        }
    }

    BackHandler(enabled = etape != Etape.Choix) {
        etape = if (etape == Etape.Calque) Etape.Cadrage else Etape.Choix
    }

    Column(
        modifier = Modifier
            .safeDrawingPadding()
            .verticalScroll(rememberScrollState())
            .padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text("Bobinou", style = MaterialTheme.typography.displaySmall)

        when (etape) {
            Etape.Choix -> Choix(
                clair = clair,
                onClair = { clair = it },
                onChoisir = {
                    choisir.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                },
            )

            Etape.Cadrage -> photo?.let { p ->
                EtapeCadrage(
                    photo = p,
                    pieces = pieces,
                    coins = coins,
                    onCoins = {
                        coins = it
                        traces.clear() // un coin bougé, tous les tracés sont à refaire
                    },
                    largeur = largeur,
                    hauteur = hauteur,
                    onLargeur = { largeur = it; traces.clear() },
                    onHauteur = { hauteur = it; traces.clear() },
                    occupe = enCours != null,
                    onAutrePhoto = { etape = Etape.Choix },
                    onTracer = ::tracer,
                )
            }

            Etape.Calque -> EtapeCalque(
                calque = traces[detail],
                detail = detail,
                onDetail = {
                    detail = it
                    tracer()
                },
                occupe = enCours != null,
                onRecadrer = { etape = Etape.Cadrage },
                onExporter = {
                    val nom = photo?.nom ?: "modele"
                    exporter.launch("calque-$nom-${detail.name.lowercase()}.pdf")
                },
            )
        }

        enCours?.let {
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp)
                Text(it, style = MaterialTheme.typography.bodyMedium)
            }
        }
        erreur?.let { Text(it, color = MaterialTheme.colorScheme.error) }
    }
}

private enum class Etape { Choix, Cadrage, Calque }

@Composable
private fun Choix(clair: Boolean, onClair: (Boolean) -> Unit, onChoisir: () -> Unit) {
    Text("Du modèle au calque", style = MaterialTheme.typography.titleLarge)
    Text(
        "Choisis la photo du modèle. Je repère la pièce et propose ses coins ; tu les ajustes, " +
            "puis j'en tire un calque à l'envers, en bandes, prêt à imprimer à l'échelle 1.",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Switch(checked = clair, onCheckedChange = onClair)
        Text("Feuille claire sur fond sombre (un calque fait main)", style = MaterialTheme.typography.bodyMedium)
    }
    Button(onClick = onChoisir, modifier = Modifier.fillMaxWidth()) { Text("Choisir une photo") }
}

@Composable
private fun EtapeCadrage(
    photo: Photo,
    pieces: List<Piece>,
    coins: List<Offset>,
    onCoins: (List<Offset>) -> Unit,
    largeur: String,
    hauteur: String,
    onLargeur: (String) -> Unit,
    onHauteur: (String) -> Unit,
    occupe: Boolean,
    onAutrePhoto: () -> Unit,
    onTracer: () -> Unit,
) {
    Text("Cadrer", style = MaterialTheme.typography.titleLarge)
    Text(
        if (pieces.isEmpty()) {
            "Je n'ai pas trouvé la pièce : place les quatre coins à la main."
        } else {
            "Vérifie les coins et fais-les glisser s'ils débordent. Une proposition, pas une décision."
        },
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    if (coins.size == 4) Cadrage(photo, coins, onCoins)

    if (pieces.size > 1) {
        Text("${pieces.size} pièces sur la photo", style = MaterialTheme.typography.labelMedium)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            pieces.forEachIndexed { i, piece ->
                val siens = piece.coins.map { Offset(it.x.toFloat(), it.y.toFloat()) }
                FilterChip(
                    selected = siens == coins,
                    onClick = { onCoins(siens) },
                    label = { Text("Pièce ${i + 1}") },
                )
            }
        }
    }

    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Cote("Largeur (cm)", largeur, onLargeur, Modifier.weight(1f))
        Cote("Hauteur (cm)", hauteur, onHauteur, Modifier.weight(1f))
    }
    Text(
        "Les cotes de l'ouvrage, relevées au mètre : elles fixent l'échelle du PDF et toutes les surfaces.",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )

    val l = Geometrie.cote(largeur)
    val h = Geometrie.cote(hauteur)
    if (l != null && h != null && coins.size == 4) {
        val facteur = try {
            agrandissement(coins.map { Point(it.x.toDouble(), it.y.toDouble()) }, l, h)
        } catch (e: ErreurCalque) {
            null
        }
        facteur?.let { Agrandissement(it) }
    }

    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        OutlinedButton(onClick = onAutrePhoto, modifier = Modifier.weight(1f)) { Text("Autre photo") }
        Button(onClick = onTracer, enabled = !occupe && coins.size == 4, modifier = Modifier.weight(1f)) {
            Text("Tracer le calque")
        }
    }
}

/**
 * Galice, p. 177 : au-delà d'une dizaine de fois, « le moindre petit moucheté
 * devient un groupe de taches ». On prévient avant de tracer.
 */
@Composable
private fun Agrandissement(facteur: Double) {
    val risque = facteur > 10
    Text(
        "Agrandissement de la photo à l'ouvrage : ×${un(facteur)}" +
            if (risque) " — ta photo est petite pour un ouvrage de cette taille, le tracé va se fragmenter." else "",
        style = MaterialTheme.typography.bodyMedium,
        color = if (risque) Atelier.danger else Atelier.measure,
    )
}

@Composable
private fun EtapeCalque(
    calque: Calque?,
    detail: Detail,
    onDetail: (Detail) -> Unit,
    occupe: Boolean,
    onRecadrer: () -> Unit,
    onExporter: () -> Unit,
) {
    var teintes by remember { mutableStateOf(true) }
    val reglage = niveau(detail)

    Text("Calque", style = MaterialTheme.typography.titleLarge)
    Text("Détail", style = MaterialTheme.typography.labelMedium)
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Detail.entries.forEach { d ->
            FilterChip(
                selected = d == detail,
                onClick = { onDetail(d) },
                enabled = !occupe,
                label = { Text(d.name.lowercase().replaceFirstChar { it.titlecase() }) },
            )
        }
    }
    Text(
        "${reglage.tons} tons · zones d'au moins ${un(reglage.aireMinCm2)} cm² · bandes de ${reglage.pasCm} cm",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )

    if (calque == null) return

    Text(
        "À l'envers, comme il s'emploie. Les tirets orange sont les lignes de cordeau.",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    ApercuCalque(calque, teintes)
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Switch(checked = teintes, onCheckedChange = { teintes = it })
        Text("Teinter les zones", style = MaterialTheme.typography.bodyMedium)
    }

    val m = calque.mesures
    Text("Mesures", style = MaterialTheme.typography.titleMedium)
    Mesure("Zones fermées", "${m.zonesFermees}")
    Mesure("Dont sous 1 cm²", "${m.zonesSous1cm2}", alerte = m.zonesSous1cm2 > 0u)
    Mesure("Aire médiane", "${un(m.aireMedianeCm2)} cm²")
    Mesure("Longueur tracée", "${cm(m.longueurTraceeCm)} cm")
    Mesure("Bandes", "${calque.bandes.size} × ${reglage.pasCm} cm, ${m.pagesA4} pages A4")
    if (m.zonesSous1cm2 > 0u) {
        Text(
            "À 5 fils/cm, une zone d'un cm² fait 5 fils sur 5 duites : c'est du bruit de photo. " +
                "Essaie un détail plus large.",
            style = MaterialTheme.typography.bodyMedium,
            color = Atelier.danger,
        )
    }

    Text("Tons", style = MaterialTheme.typography.titleMedium)
    calque.tons.filter { it.partPct >= 0.5 }.forEach { ton ->
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Box(
                Modifier
                    .size(20.dp)
                    .background(couleur(ton.rvb), RoundedCornerShape(4.dp)),
            )
            Text(
                "${ton.rvb} · ${cm(ton.surfaceCm2)} cm² · ${un(ton.partPct)} %",
                style = MaterialTheme.typography.bodyMedium,
            )
        }
    }

    Text("Laine", style = MaterialTheme.typography.titleMedium)
    val poids = try {
        // Point nominal du prototype : 1,5 kg/m², 15 % de marge, 45 cm de montage, rang 4.
        chiffrer(calque.largeurCm, calque.hauteurCm, 1.5, 0.15, 0.45, 4u)
    } catch (e: ErreurChiffrage) {
        null
    }
    poids?.let {
        Text(
            "Trame ${kg(it.trameKg)} · chaîne ${kg(it.chaineKg)} · total ${kg(it.totalKg)}",
            style = MaterialTheme.typography.bodyLarge,
        )
    }

    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        OutlinedButton(onClick = onRecadrer, modifier = Modifier.weight(1f)) { Text("Recadrer") }
        Button(onClick = onExporter, enabled = !occupe, modifier = Modifier.weight(1f)) { Text("Exporter le PDF") }
    }
    Text(
        "Vérifie à l'impression : le témoin en bas de chaque page doit mesurer 100 mm.",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

@Composable
private fun Mesure(libelle: String, valeur: String, alerte: Boolean = false) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
        Text(libelle, style = MaterialTheme.typography.bodyMedium)
        Text(valeur, style = MaterialTheme.typography.bodyMedium, color = if (alerte) Atelier.danger else Atelier.measure)
    }
}

@Composable
private fun Cote(libelle: String, valeur: String, onChange: (String) -> Unit, modifier: Modifier) {
    OutlinedTextField(
        value = valeur,
        onValueChange = onChange,
        label = { Text(libelle) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
        modifier = modifier.fillMaxWidth(),
    )
}

private fun cm(v: Double) = String.format(Locale.FRANCE, "%.0f", v)
private fun un(v: Double) = String.format(Locale.FRANCE, "%.1f", v)
private fun kg(v: Double) = String.format(Locale.FRANCE, "%.2f kg", v)
