package com.veyra.app.protocol

import java.nio.ByteBuffer
import java.nio.ByteOrder

object VeyraButtons {
    const val DPAD_UP: Int = 1 shl 0
    const val DPAD_DOWN: Int = 1 shl 1
    const val DPAD_LEFT: Int = 1 shl 2
    const val DPAD_RIGHT: Int = 1 shl 3
    const val START: Int = 1 shl 4
    const val BACK: Int = 1 shl 5
    const val LEFT_THUMB: Int = 1 shl 6
    const val RIGHT_THUMB: Int = 1 shl 7
    const val LEFT_SHOULDER: Int = 1 shl 8
    const val RIGHT_SHOULDER: Int = 1 shl 9
    const val GUIDE: Int = 1 shl 10
    const val SOUTH_A: Int = 1 shl 12
    const val EAST_B: Int = 1 shl 13
    const val WEST_X: Int = 1 shl 14
    const val NORTH_Y: Int = 1 shl 15
}

data class InputPacket(
    val sessionToken: Int = 0,
    val playerSlot: Int = 1,
    val hasImu: Boolean = false,
    val modeId: Int = 0,
    val sequence: Int = 0,
    val timestampMs: Int = 0,
    val buttons: Int = 0,
    val leftStickX: Short = 0,
    val leftStickY: Short = 0,
    val rightStickX: Short = 0,
    val rightStickY: Short = 0,
    val leftTrigger: Int = 0,
    val rightTrigger: Int = 0,
    val gyroX: Short = 0,
    val gyroY: Short = 0,
    val gyroZ: Short = 0,
    val accelX: Short = 0,
    val accelY: Short = 0,
) {
    fun encode(): ByteArray {
        val bytes = ByteArray(PACKET_SIZE_BYTES)
        val buf = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
        buf.put(0x56.toByte()) // 'V'
        buf.put(0x59.toByte()) // 'Y'
        buf.put(PROTOCOL_VERSION.toByte())
        buf.put(PKT_INPUT_STATE.toByte())
        buf.putInt(sessionToken)
        buf.put(playerSlot.toByte())
        buf.put((if (hasImu) 1 else 0).toByte())
        buf.putShort(modeId.toShort())
        buf.putInt(sequence)
        buf.putInt(timestampMs)
        buf.putInt(buttons)
        buf.putShort(leftStickX)
        buf.putShort(leftStickY)
        buf.putShort(rightStickX)
        buf.putShort(rightStickY)
        buf.put(leftTrigger.coerceIn(0, 255).toByte())
        buf.put(rightTrigger.coerceIn(0, 255).toByte())
        buf.putShort(gyroX)
        buf.putShort(gyroY)
        buf.putShort(gyroZ)
        buf.putShort(accelX)
        buf.putShort(accelY)
        val checksum = fnv1a32(bytes, 44)
        buf.putInt(checksum)
        return bytes
    }

    companion object {
        const val PROTOCOL_VERSION = 1
        const val PKT_INPUT_STATE = 0x01
        const val PACKET_SIZE_BYTES = 48

        fun fnv1a32(data: ByteArray, length: Int = data.size): Int {
            var hash = 0x811c9dc5.toInt()
            for (i in 0 until length) {
                hash = hash xor (data[i].toInt() and 0xFF)
                hash *= 0x01000193
            }
            return hash
        }
    }
}
