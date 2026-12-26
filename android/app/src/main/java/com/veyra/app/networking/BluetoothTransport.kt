package com.veyra.app.networking

import android.annotation.SuppressLint
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothSocket
import android.content.Context
import com.veyra.app.protocol.HeartbeatPacket
import com.veyra.app.protocol.InputPacket
import com.veyra.app.protocol.RumblePacket
import com.veyra.app.protocol.VeyraProtocol
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStream
import java.io.InputStreamReader
import java.io.OutputStream
import java.util.UUID

class BluetoothVeyraClient(
    private val device: BluetoothDevice,
) : ControllerTransport {
    private var socket: BluetoothSocket? = null
    private var input: InputStream? = null
    private var output: OutputStream? = null
    private var sequence: Int = 0

    override val label: String
        @SuppressLint("MissingPermission")
        get() = "BT:" + (device.name ?: device.address)

    @Volatile
    override var playerSlot: Int = 0
        private set

    @Volatile
    override var sessionToken: Int = 0
        private set

    @SuppressLint("MissingPermission")
    suspend fun pair(displayName: String, pin: String): PairResult = withContext(Dispatchers.IO) {
        try {
            val s = device.createRfcommSocketToServiceRecord(SPP_UUID)
            s.connect()
            socket = s
            val ins = s.inputStream
            val outs = s.outputStream
            input = ins
            output = outs

            val req = JSONObject()
                .put("display_name", displayName.ifBlank { "Bluetooth Android" })
                .put("pin", pin.trim())
                .toString() + "\n"
            outs.write(req.toByteArray(Charsets.UTF_8))
            outs.flush()

            val reader = BufferedReader(InputStreamReader(ins))
            val line = reader.readLine()
                ?: return@withContext PairResult(ok = false, error = "No Bluetooth pairing response")
            val json = JSONObject(line)
            if (!json.optBoolean("ok", false)) {
                return@withContext PairResult(ok = false, error = json.optString("error", "BT pairing rejected"))
            }
            val slot = json.optInt("player_slot", 1)
            val token = json.optLong("session_token", 0L).toInt()
            playerSlot = slot
            sessionToken = token
            PairResult(ok = true, playerSlot = slot, sessionToken = token)
        } catch (e: Exception) {
            disconnect()
            PairResult(ok = false, error = e.message ?: "Bluetooth SPP connection failed")
        }
    }

    override suspend fun sendInput(packet: InputPacket) = withContext(Dispatchers.IO) {
        val outs = output ?: return@withContext
        if (sessionToken == 0) return@withContext
        sequence += 1
        val payload = packet.copy(
            sessionToken = sessionToken,
            playerSlot = playerSlot,
            sequence = sequence,
            timestampMs = (System.currentTimeMillis() and 0xFFFF_FFFFL).toInt(),
        ).encode()
        synchronized(outs) {
            outs.write(payload)
            outs.flush()
        }
    }

    override suspend fun sendHeartbeat() = withContext(Dispatchers.IO) {
        val outs = output ?: return@withContext
        if (sessionToken == 0) return@withContext
        val nowMs = (System.currentTimeMillis() and 0xFFFF_FFFFL).toInt()
        val payload = HeartbeatPacket(playerSlot = playerSlot, clientTimestampMs = nowMs).encode()
        synchronized(outs) {
            outs.write(payload)
            outs.flush()
        }
    }

    override fun receiveFeedback(
        onRumble: (RumblePacket) -> Unit,
        onHeartbeat: (rttMs: Long, targetModeId: Int, targetThemeId: Int, modePushed: Boolean) -> Unit,
    ) {
        val ins = input ?: return
        try {
            val buf = ByteArray(16)
            var read = 0
            while (read < 16) {
                val n = ins.read(buf, read, 16 - read)
                if (n <= 0) return
                read += n
            }
            HeartbeatPacket.decode(buf, 16)?.let { hb ->
                val now = (System.currentTimeMillis() and 0xFFFF_FFFFL).toInt()
                val rtt = (now - hb.clientTimestampMs).toLong().coerceIn(0L, 5000L)
                onHeartbeat(rtt, hb.targetModeId, hb.targetThemeId, (hb.flags and 1) == 1)
            }
        } catch (_: Exception) {
        }
    }

    override suspend fun disconnect() = withContext(Dispatchers.IO) {
        sessionToken = 0
        playerSlot = 0
        try { socket?.close() } catch (_: Exception) {}
        socket = null
        input = null
        output = null
    }

    companion object {
        val SPP_UUID: UUID = UUID.fromString("00001101-0000-1000-8000-00805F9B34FB")

        @SuppressLint("MissingPermission")
        fun bondedDevices(context: Context): List<BluetoothDevice> {
            val manager = context.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager
            val adapter: BluetoothAdapter? = manager?.adapter
            return try {
                adapter?.bondedDevices?.toList() ?: emptyList()
            } catch (_: SecurityException) {
                emptyList()
            }
        }
    }
}
