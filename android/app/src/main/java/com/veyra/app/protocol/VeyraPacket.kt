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

    fun maskFromName(name: String): Int = when (name) {
        "DPAD_UP" -> DPAD_UP
        "DPAD_DOWN" -> DPAD_DOWN
        "DPAD_LEFT" -> DPAD_LEFT
        "DPAD_RIGHT" -> DPAD_RIGHT
        "START" -> START
        "BACK" -> BACK
        "LEFT_SHOULDER" -> LEFT_SHOULDER
        "RIGHT_SHOULDER" -> RIGHT_SHOULDER
        "EAST_B" -> EAST_B
        "WEST_X" -> WEST_X
        "NORTH_Y" -> NORTH_Y
        else -> SOUTH_A
    }
}

object VeyraModes {
    const val GAMEPAD = 0
    const val RACING_WHEEL = 1
    const val AIRCRAFT_COCKPIT = 2
    const val HORSE_RIDING = 3
    const val TRUCK_SIM = 4
    const val SPACE_PANEL = 5
    const val CUSTOM = 6

    fun label(modeId: Int): String = when (modeId) {
        RACING_WHEEL -> "Wheel"
        AIRCRAFT_COCKPIT -> "Flight"
        HORSE_RIDING -> "Horse"
        TRUCK_SIM -> "Truck"
        SPACE_PANEL -> "Space"
        CUSTOM -> "Custom"
        else -> "Pad"
    }
}

object VeyraProtocol {
    const val PROTOCOL_VERSION = 1
    const val MAGIC_V: Byte = 0x56
    const val MAGIC_Y: Byte = 0x59
    const val PKT_INPUT_STATE = 0x01
    const val PKT_HEARTBEAT = 0x02
    const val PKT_RUMBLE_FEEDBACK = 0x10
    const val INPUT_SIZE_BYTES = 48
    const val HEARTBEAT_SIZE_BYTES = 16
    const val RUMBLE_SIZE_BYTES = 16
    const val DISCOVERY_QUERY = "VEYRA_DISCOVER"

    fun fnv1a32(data: ByteArray, length: Int = data.size): Int {
        var hash = 0x811c9dc5.toInt()
        for (i in 0 until length) {
            hash = hash xor (data[i].toInt() and 0xFF)
            hash *= 0x01000193
        }
        return hash
    }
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
        buf.put(VeyraProtocol.MAGIC_V)
        buf.put(VeyraProtocol.MAGIC_Y)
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
        buf.putInt(fnv1a32(bytes, 44))
        return bytes
    }

    companion object {
        const val PROTOCOL_VERSION = VeyraProtocol.PROTOCOL_VERSION
        const val PKT_INPUT_STATE = VeyraProtocol.PKT_INPUT_STATE
        const val PACKET_SIZE_BYTES = VeyraProtocol.INPUT_SIZE_BYTES

        fun fnv1a32(data: ByteArray, length: Int = data.size): Int =
            VeyraProtocol.fnv1a32(data, length)
    }
}

data class HeartbeatPacket(
    val playerSlot: Int,
    val targetModeId: Int = 0,
    val targetThemeId: Int = 0,
    val flags: Int = 0,
    val clientTimestampMs: Int,
) {
    fun encode(): ByteArray {
        val bytes = ByteArray(VeyraProtocol.HEARTBEAT_SIZE_BYTES)
        val buf = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
        buf.put(VeyraProtocol.MAGIC_V)
        buf.put(VeyraProtocol.MAGIC_Y)
        buf.put(VeyraProtocol.PROTOCOL_VERSION.toByte())
        buf.put(VeyraProtocol.PKT_HEARTBEAT.toByte())
        buf.put(playerSlot.toByte())
        buf.put(targetModeId.toByte())
        buf.put(targetThemeId.toByte())
        buf.put(flags.toByte())
        buf.putInt(clientTimestampMs)
        buf.putInt(VeyraProtocol.fnv1a32(bytes, 12))
        return bytes
    }

    companion object {
        fun decode(data: ByteArray, length: Int = data.size): HeartbeatPacket? {
            if (length < VeyraProtocol.HEARTBEAT_SIZE_BYTES) return null
            if (data[0] != VeyraProtocol.MAGIC_V || data[1] != VeyraProtocol.MAGIC_Y) return null
            if ((data[2].toInt() and 0xFF) != VeyraProtocol.PROTOCOL_VERSION) return null
            if ((data[3].toInt() and 0xFF) != VeyraProtocol.PKT_HEARTBEAT) return null
            val buf = ByteBuffer.wrap(data, 0, VeyraProtocol.HEARTBEAT_SIZE_BYTES).order(ByteOrder.LITTLE_ENDIAN)
            if (buf.getInt(12) != VeyraProtocol.fnv1a32(data, 12)) return null
            return HeartbeatPacket(
                playerSlot = buf.get(4).toInt() and 0xFF,
                targetModeId = buf.get(5).toInt() and 0xFF,
                targetThemeId = buf.get(6).toInt() and 0xFF,
                flags = buf.get(7).toInt() and 0xFF,
                clientTimestampMs = buf.getInt(8),
            )
        }
    }
}

data class RumblePacket(
    val playerSlot: Int,
    val strongMotor: Int,
    val weakMotor: Int,
    val durationMs: Int,
) {
    fun encode(): ByteArray {
        val bytes = ByteArray(VeyraProtocol.RUMBLE_SIZE_BYTES)
        val buf = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
        buf.put(VeyraProtocol.MAGIC_V)
        buf.put(VeyraProtocol.MAGIC_Y)
        buf.put(VeyraProtocol.PROTOCOL_VERSION.toByte())
        buf.put(VeyraProtocol.PKT_RUMBLE_FEEDBACK.toByte())
        buf.put(playerSlot.toByte())
        buf.put(strongMotor.coerceIn(0, 255).toByte())
        buf.put(weakMotor.coerceIn(0, 255).toByte())
        buf.put(0)
        buf.putShort(durationMs.coerceIn(0, 65535).toShort())
        buf.putShort(0)
        buf.putInt(VeyraProtocol.fnv1a32(bytes, 12))
        return bytes
    }

    companion object {
        fun decode(data: ByteArray, length: Int = data.size): RumblePacket? {
            if (length < VeyraProtocol.RUMBLE_SIZE_BYTES) return null
            if (data[0] != VeyraProtocol.MAGIC_V || data[1] != VeyraProtocol.MAGIC_Y) return null
            if ((data[2].toInt() and 0xFF) != VeyraProtocol.PROTOCOL_VERSION) return null
            if ((data[3].toInt() and 0xFF) != VeyraProtocol.PKT_RUMBLE_FEEDBACK) return null
            val buf = ByteBuffer.wrap(data, 0, VeyraProtocol.RUMBLE_SIZE_BYTES).order(ByteOrder.LITTLE_ENDIAN)
            if (buf.getInt(12) != VeyraProtocol.fnv1a32(data, 12)) return null
            return RumblePacket(
                playerSlot = buf.get(4).toInt() and 0xFF,
                strongMotor = buf.get(5).toInt() and 0xFF,
                weakMotor = buf.get(6).toInt() and 0xFF,
                durationMs = buf.getShort(8).toInt() and 0xFFFF,
            )
        }
    }
}
