package app.bobinou

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.bobinou.core.Detail
import app.bobinou.core.ErreurChiffrage
import app.bobinou.core.chiffrer
import app.bobinou.core.decouper
import app.bobinou.core.niveau
import app.bobinou.core.recouvrementCm
import app.bobinou.ui.theme.Atelier
import app.bobinou.ui.theme.BobinouTheme
import java.util.Locale

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            BobinouTheme {
                Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
                    Socle()
                }
            }
        }
    }
}

/**
 * Écran de vérification du socle : chaque chiffre affiché vient du cœur Rust.
 * Il disparaîtra avec le vrai parcours en six étapes.
 */
@Composable
private fun Socle() {
    var largeur by remember { mutableStateOf("60") }
    var hauteur by remember { mutableStateOf("100") }
    var detail by remember { mutableStateOf(Detail.MOYEN) }

    val l = largeur.replace(',', '.').toDoubleOrNull() ?: 0.0
    val h = hauteur.replace(',', '.').toDoubleOrNull() ?: 0.0
    val reglage = niveau(detail)
    val bandes = decouper(h, reglage.pasCm, recouvrementCm())
    val poids = try {
        // Point nominal du prototype : 1,5 kg/m², 15 % de marge, 45 cm de montage, rang 4.
        chiffrer(l, h, 1.5, 0.15, 0.45, 4u)
    } catch (e: ErreurChiffrage) {
        null
    }

    Column(
        modifier = Modifier
            .safeDrawingPadding()
            .verticalScroll(rememberScrollState())
            .padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text("Bobinou", style = MaterialTheme.typography.displaySmall)
        Text(
            "Le socle tourne : ces chiffres sortent du cœur Rust.",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )

        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Cote("Largeur (cm)", largeur, { largeur = it }, Modifier.weight(1f))
            Cote("Hauteur (cm)", hauteur, { hauteur = it }, Modifier.weight(1f))
        }

        Text("Détail", style = MaterialTheme.typography.labelMedium)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Detail.entries.forEach { d ->
                FilterChip(
                    selected = d == detail,
                    onClick = { detail = d },
                    label = { Text(d.name.lowercase().replaceFirstChar { it.titlecase() }) },
                )
            }
        }

        Text("Calque", style = MaterialTheme.typography.titleMedium)
        Text(
            "${reglage.tons} tons · bandes de ${reglage.pasCm} cm · ${bandes.size} bandes",
            style = MaterialTheme.typography.bodyLarge,
        )
        bandes.forEach { b ->
            Text(
                "Bande ${b.numero} : ${cm(b.yBasCm)} → ${cm(b.yHautCm)} cm, cordeau à ${cm(b.cordeauCm)} cm",
                style = MaterialTheme.typography.bodyMedium,
                color = Atelier.measure,
            )
        }

        Text("Laine", style = MaterialTheme.typography.titleMedium)
        if (poids == null) {
            Text("Indique des cotes positives.", color = MaterialTheme.colorScheme.error)
        } else {
            Text(
                "Trame ${kg(poids.trameKg)} · chaîne ${kg(poids.chaineKg)} · total ${kg(poids.totalKg)}",
                style = MaterialTheme.typography.bodyLarge,
            )
        }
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
private fun kg(v: Double) = String.format(Locale.FRANCE, "%.2f kg", v)
