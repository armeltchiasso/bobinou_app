package app.bobinou.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

// Jetons de design/tokens.json — direction « Atelier ».
object Atelier {
    val ground = Color(0xFFF7F2E9)
    val surface = Color(0xFFFDFBF7)
    val surfaceStrong = Color(0xFFFFFFFF)
    val ink = Color(0xFF221F1C)
    val inkSoft = Color(0xFF5A544C)
    val border = Color(0xFFE3DAC9)
    val accent = Color(0xFFB4532F)
    val accentPressed = Color(0xFF8E3F23)
    val accentSoft = Color(0xFFF0DED4)
    val measure = Color(0xFF2C3C5A)
    val danger = Color(0xFFA33327)
}

// TODO: embarquer Young Serif et Space Grotesk (res/font) ; en attendant, les
// familles système tiennent la place. Les titres n'ont qu'une graisse.
private val display = FontFamily.Serif
private val ui = FontFamily.SansSerif

private val typographie = Typography(
    displaySmall = TextStyle(fontFamily = display, fontWeight = FontWeight.Normal, fontSize = 32.sp, lineHeight = 36.sp),
    titleLarge = TextStyle(fontFamily = display, fontWeight = FontWeight.Normal, fontSize = 24.sp, lineHeight = 30.sp),
    titleMedium = TextStyle(fontFamily = display, fontWeight = FontWeight.Normal, fontSize = 19.sp, lineHeight = 26.sp),
    bodyLarge = TextStyle(fontFamily = ui, fontSize = 16.sp, lineHeight = 24.sp, fontFeatureSettings = "tnum"),
    bodyMedium = TextStyle(fontFamily = ui, fontSize = 15.sp, lineHeight = 22.sp, fontFeatureSettings = "tnum"),
    labelLarge = TextStyle(fontFamily = ui, fontWeight = FontWeight.SemiBold, fontSize = 16.sp, lineHeight = 20.sp),
    labelMedium = TextStyle(fontFamily = ui, fontWeight = FontWeight.Medium, fontSize = 14.sp, lineHeight = 20.sp),
)

private val couleurs = lightColorScheme(
    primary = Atelier.accent,
    onPrimary = Color.White,
    primaryContainer = Atelier.accentSoft,
    onPrimaryContainer = Atelier.accentPressed,
    secondary = Atelier.measure,
    background = Atelier.ground,
    onBackground = Atelier.ink,
    surface = Atelier.surface,
    onSurface = Atelier.ink,
    onSurfaceVariant = Atelier.inkSoft,
    outline = Atelier.border,
    error = Atelier.danger,
)

@Composable
fun BobinouTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = couleurs, typography = typographie, content = content)
}
