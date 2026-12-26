package com.veyra.app.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

data class VeyraPalette(
    val id: String,
    val bg: Color,
    val panel: Color,
    val accent: Color,
    val secondary: Color,
    val text: Color = Color(0xFFE8EDF7),
)

val VeyraThemes = listOf(
    VeyraPalette("midnight", Color(0xFF0B1020), Color(0xFF151D32), Color(0xFF3478F6), Color(0xFF22D3EE)),
    VeyraPalette("cyber", Color(0xFF0D0B1E), Color(0xFF1A1635), Color(0xFF8B5CF6), Color(0xFF22D3EE)),
    VeyraPalette("tactical", Color(0xFF0F1412), Color(0xFF1A231F), Color(0xFF10B981), Color(0xFFF59E0B)),
    VeyraPalette("minimal", Color(0xFF111318), Color(0xFF1B1F27), Color(0xFFE5E7EB), Color(0xFF60A5FA)),
)

val VeyraMidnight = Color(0xFF0B1020)
val VeyraPanel = Color(0xFF151D32)
val VeyraElectric = Color(0xFF3478F6)
val VeyraCyan = Color(0xFF22D3EE)
val VeyraText = Color(0xFFE8EDF7)

@Composable
fun VeyraTheme(themeIndex: Int = 0, content: @Composable () -> Unit) {
    val p = VeyraThemes.getOrElse(themeIndex) { VeyraThemes.first() }
    MaterialTheme(
        colorScheme = darkColorScheme(
            primary = p.accent,
            secondary = p.secondary,
            tertiary = p.secondary,
            background = p.bg,
            surface = p.panel,
            onPrimary = Color.White,
            onBackground = p.text,
            onSurface = p.text,
        ),
        content = content,
    )
}
