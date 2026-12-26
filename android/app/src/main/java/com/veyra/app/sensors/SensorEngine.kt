package com.veyra.app.sensors

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager

data class ImuSnapshot(
    val gyroX: Short = 0,
    val gyroY: Short = 0,
    val gyroZ: Short = 0,
    val accelX: Short = 0,
    val accelY: Short = 0,
)

class SensorEngine(
    context: Context,
    private val onUpdate: (ImuSnapshot) -> Unit,
) : SensorEventListener {
    private val manager = context.getSystemService(Context.SENSOR_SERVICE) as SensorManager
    private val gyro = manager.getDefaultSensor(Sensor.TYPE_GYROSCOPE)
    private val accel = manager.getDefaultSensor(Sensor.TYPE_ACCELEROMETER)
    private var latest = ImuSnapshot()

    fun start() {
        gyro?.let { manager.registerListener(this, it, SensorManager.SENSOR_DELAY_GAME) }
        accel?.let { manager.registerListener(this, it, SensorManager.SENSOR_DELAY_GAME) }
    }

    fun stop() {
        manager.unregisterListener(this)
    }

    override fun onSensorChanged(event: SensorEvent) {
        when (event.sensor.type) {
            Sensor.TYPE_GYROSCOPE -> {
                latest = latest.copy(
                    gyroX = (event.values[0] * 1000f).toInt().coerceIn(-32768, 32767).toShort(),
                    gyroY = (event.values[1] * 1000f).toInt().coerceIn(-32768, 32767).toShort(),
                    gyroZ = (event.values[2] * 1000f).toInt().coerceIn(-32768, 32767).toShort(),
                )
            }
            Sensor.TYPE_ACCELEROMETER -> {
                latest = latest.copy(
                    accelX = (event.values[0] * 100f).toInt().coerceIn(-32768, 32767).toShort(),
                    accelY = (event.values[1] * 100f).toInt().coerceIn(-32768, 32767).toShort(),
                )
            }
        }
        onUpdate(latest)
    }

    override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) = Unit
}
