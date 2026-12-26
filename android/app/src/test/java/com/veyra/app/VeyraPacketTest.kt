package com.veyra.app

import com.veyra.app.protocol.HeartbeatPacket
import com.veyra.app.protocol.InputPacket
import com.veyra.app.protocol.RumblePacket
import com.veyra.app.protocol.VeyraButtons
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test

class VeyraPacketTest {
    @Test
    fun encodesExpectedInputHeaderAndSize() {
        val encoded = InputPacket(
            sessionToken = 0x12345678,
            playerSlot = 1,
            buttons = VeyraButtons.SOUTH_A,
            rightTrigger = 255,
        ).encode()
        assertEquals(48, encoded.size)
        assertEquals(0x56.toByte(), encoded[0])
        assertEquals(0x59.toByte(), encoded[1])
        assertEquals(1.toByte(), encoded[2])
        assertEquals(1.toByte(), encoded[3])
        assertEquals(255.toByte(), encoded[33])
    }

    @Test
    fun roundTripsRumblePacket() {
        val raw = RumblePacket(playerSlot = 2, strongMotor = 210, weakMotor = 140, durationMs = 320).encode()
        assertEquals(16, raw.size)
        val decoded = RumblePacket.decode(raw)
        assertNotNull(decoded)
        assertEquals(2, decoded?.playerSlot)
        assertEquals(320, decoded?.durationMs)
    }

    @Test
    fun roundTripsHeartbeatPacket() {
        val raw = HeartbeatPacket(playerSlot = 1, targetModeId = 2, targetThemeId = 1, flags = 1, clientTimestampMs = 123456).encode()
        assertEquals(16, raw.size)
        val decoded = HeartbeatPacket.decode(raw)
        assertNotNull(decoded)
        assertEquals(2, decoded?.targetModeId)
        assertEquals(1, decoded?.targetThemeId)
        assertEquals(1, decoded?.flags)
    }
}
