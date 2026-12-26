package com.veyra.app.ui.controller

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import kotlin.math.hypot

@Composable
fun AnalogStickCanvas(
    modifier: Modifier = Modifier.size(140.dp),
    accent: Color = Color(0xFF3478F6),
    onAxisChange: (x: Float, y: Float) -> Unit,
) {
    var knobOffset by remember { mutableStateOf(Offset.Zero) }

    Canvas(
        modifier = modifier.pointerInput(Unit) {
            detectDragGestures(
                onDragEnd = { knobOffset = Offset.Zero; onAxisChange(0f, 0f) },
                onDragCancel = { knobOffset = Offset.Zero; onAxisChange(0f, 0f) },
                onDrag = { change, dragAmount ->
                    change.consume()
                    val radius = size.width / 2f * 0.72f
                    val next = knobOffset + dragAmount
                    val dist = hypot(next.x, next.y)
                    val clamped = if (dist > radius) Offset(next.x / dist * radius, next.y / dist * radius) else next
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

@Composable
fun SteeringWheelCanvas(
    modifier: Modifier = Modifier.size(196.dp),
    accent: Color = Color(0xFF3478F6),
    onSteerChange: (Float) -> Unit,
) {
    var angleDeg by remember { mutableFloatStateOf(0f) }

    Canvas(
        modifier = modifier.pointerInput(Unit) {
            detectDragGestures(
                onDragEnd = { angleDeg = 0f; onSteerChange(0f) },
                onDragCancel = { angleDeg = 0f; onSteerChange(0f) },
                onDrag = { change, dragAmount ->
                    change.consume()
                    angleDeg = (angleDeg + dragAmount.x * 0.9f).coerceIn(-135f, 135f)
                    onSteerChange((angleDeg / 135f).coerceIn(-1f, 1f))
                },
            )
        },
    ) {
        val center = Offset(size.width / 2f, size.height / 2f)
        val r = size.minDimension / 2f - 14f
        rotate(degrees = angleDeg, pivot = center) {
            drawCircle(color = Color(0xFF151D32), radius = r, center = center, style = Stroke(width = 22f))
            drawCircle(color = accent, radius = r, center = center, style = Stroke(width = 4f))
            drawLine(color = Color(0xFF94A3B8), start = Offset(center.x - r, center.y), end = Offset(center.x + r, center.y), strokeWidth = 14f)
            drawLine(color = Color(0xFF94A3B8), start = center, end = Offset(center.x, center.y + r), strokeWidth = 14f)
            drawCircle(color = accent, radius = 14f, center = Offset(center.x, center.y - r))
        }
    }
}
