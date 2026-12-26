package com.veyra.app.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

val VeyraMidnight = Color(0xFF0B1020)
val VeyraPanel = Color(0xFF151D32)
val VeyraElectric = Color(0xFF3478F6)
val VeyraViolet = Color(0xFF8B5CF6)
val VeyraCyan = Color(0xFF22D3EE)
val VeyraText = Color(0xFFE8EDF7)

private val VeyraDarkScheme = darkColorScheme(
    primary = VeyraElectric,
    secondary = VeyraViolet,
    tertiary = VeyraCyan,
    background = VeyraMidnight,
    surface = VeyraPanel,
    onPrimary = Color.White,
    onBackground = VeyraText,
    onSurface = VeyraText,
)

@Composable
fun VeyraTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = VeyraDarkScheme,
        content = content,
    )
}
