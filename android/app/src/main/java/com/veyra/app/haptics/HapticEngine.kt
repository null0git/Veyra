package com.veyra.app.haptics

import android.content.Context
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager

class HapticEngine(context: Context) {
    var gain: Float = 1.0f

    private val vibrator: Vibrator? = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        val manager = context.getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as? VibratorManager
        manager?.defaultVibrator
    } else {
        @Suppress("DEPRECATION")
        context.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator
    }

    fun tapFeedback(amplitude: Int = 90) {
        if (vibrator?.hasVibrator() != true) return
        val scaled = (amplitude * gain.coerceIn(0f, 1f)).toInt().coerceIn(1, 255)
        vibrator.vibrate(VibrationEffect.createOneShot(18L, scaled))
    }

    fun rumble(strongMotor: Int, weakMotor: Int, durationMs: Long) {
        if (vibrator?.hasVibrator() != true) return
        val combined = (((strongMotor * 0.7f) + (weakMotor * 0.3f)) * gain.coerceIn(0f, 1f))
            .toInt()
            .coerceIn(1, 255)
        vibrator.vibrate(VibrationEffect.createOneShot(durationMs.coerceIn(10L, 1000L), combined))
    }
}
