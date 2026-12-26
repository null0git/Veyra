package com.veyra.app

import com.veyra.app.protocol.InputPacket
import com.veyra.app.protocol.VeyraButtons
import org.junit.Assert.assertEquals
import org.junit.Test

class VeyraPacketTest {
    @Test
    fun encodesExpectedHeaderAndSize() {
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
}
