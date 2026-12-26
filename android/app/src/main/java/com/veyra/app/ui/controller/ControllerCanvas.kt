package com.veyra.app.ui.controller

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import kotlin.math.hypot

/**
 * Low-overhead Compose Canvas analog joystick decoupled from animations.
 * Reports normalized axes in [-1f, 1f] for encoding into VeyraPacket.
 */
@Composable
fun AnalogStickCanvas(
    modifier: Modifier = Modifier.size(148.dp),
    accent: Color = Color(0xFF3478F6),
    onAxisChange: (x: Float, y: Float) -> Unit,
) {
    var knobOffset by remember { mutableStateOf(Offset.Zero) }

    Canvas(
        modifier = modifier.pointerInput(Unit) {
            detectDragGestures(
                onDragEnd = {
                    knobOffset = Offset.Zero
                    onAxisChange(0f, 0f)
                },
                onDragCancel = {
                    knobOffset = Offset.Zero
                    onAxisChange(0f, 0f)
                },
                onDrag = { change, dragAmount ->
                    change.consume()
                    val radius = size.width / 2f * 0.72f
                    val next = knobOffset + dragAmount
                    val dist = hypot(next.x, next.y)
                    val clamped = if (dist > radius) {
                        Offset(next.x / dist * radius, next.y / dist * radius)
                    } else {
                        next
                    }
                    knobOffset = clamped
                    onAxisChange((clamped.x / radius).coerceIn(-1f, 1f), (clamped.y / radius).coerceIn(-1f, 1f))
                },
            )
        },
    ) {
        val center = Offset(size.width / 2f, size.height / 2f)
        val outerRadius = size.minDimension / 2f - 6f
        drawCircle(color = Color(0xFF151D32), radius = outerRadius, center = center)
        drawCircle(color = accent.copy(alpha = 0.65f), radius = outerRadius, center = center, style = Stroke(width = 4f))
        drawCircle(color = accent, radius = outerRadius * 0.36f, center = center + knobOffset)
    }
}
