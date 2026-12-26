package com.veyra.app.networking

import com.veyra.app.protocol.HeartbeatPacket
import com.veyra.app.protocol.InputPacket
import com.veyra.app.protocol.RumblePacket
import com.veyra.app.protocol.VeyraProtocol
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStreamReader
import java.io.PrintWriter
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Socket
import java.net.SocketTimeoutException

data class CustomStudioControl(
    val id: String,
    val label: String,
    val kind: String,
    val binding: String,
    val xPct: Float,
    val yPct: Float,
    val size: Float,
)

data class DiscoveredServer(
    val host: String,
    val name: String,
    val udpPort: Int,
    val tcpPort: Int,
    val version: String,
    val activeClients: Int,
)

data class PairResult(
    val ok: Boolean,
    val playerSlot: Int = 0,
    val sessionToken: Int = 0,
    val udpPort: Int = 48150,
    val error: String? = null,
)

interface ControllerTransport {
    val label: String
    val playerSlot: Int
    val sessionToken: Int
    suspend fun sendInput(packet: InputPacket)
    suspend fun sendHeartbeat()
    fun receiveFeedback(
        onRumble: (RumblePacket) -> Unit,
        onHeartbeat: (rttMs: Long, targetModeId: Int, targetThemeId: Int, modePushed: Boolean) -> Unit,
    )
    suspend fun fetchCustomControls(): List<CustomStudioControl> = emptyList()
    suspend fun disconnect()
}

class VeyraClient(
    private val host: String,
    private var udpPort: Int = 48150,
    private val tcpPort: Int = 48151,
) : ControllerTransport {
    private val udpSocket = DatagramSocket().apply { soTimeout = 250 }
    private val address: InetAddress by lazy { InetAddress.getByName(host) }
    private var sequence: Int = 0

    override val label: String = host

    @Volatile
    override var playerSlot: Int = 0
        private set

    @Volatile
    override var sessionToken: Int = 0
        private set

    suspend fun pair(displayName: String, pin: String, transport: String = "wifi"): PairResult =
        withContext(Dispatchers.IO) {
            try {
                Socket().use { socket ->
                    socket.connect(InetSocketAddress(host, tcpPort), 4000)
                    socket.soTimeout = 4000
                    val writer = PrintWriter(socket.getOutputStream(), true)
                    val reader = BufferedReader(InputStreamReader(socket.getInputStream()))
                    val req = JSONObject()
                        .put("action", "pair")
                        .put("display_name", displayName.ifBlank { "Android Controller" })
                        .put("pin", pin.trim())
                        .put("transport", transport)
                    writer.println(req.toString())
                    val line = reader.readLine()
                        ?: return@withContext PairResult(ok = false, error = "Empty response from PC")
                    val json = JSONObject(line)
                    if (!json.optBoolean("ok", false)) {
                        return@withContext PairResult(
                            ok = false,
                            error = json.optString("error", "Pairing rejected"),
                        )
                    }
                    val slot = json.optInt("player_slot", 1)
                    val token = json.optLong("session_token", 0L).toInt()
                    val serverUdp = json.optInt("udp_port", udpPort)
                    playerSlot = slot
                    sessionToken = token
                    udpPort = serverUdp
                    PairResult(ok = true, playerSlot = slot, sessionToken = token, udpPort = serverUdp)
                }
            } catch (e: Exception) {
                PairResult(ok = false, error = e.message ?: "Unable to reach $host:$tcpPort")
            }
        }

    override suspend fun fetchCustomControls(): List<CustomStudioControl> = withContext(Dispatchers.IO) {
        try {
            Socket().use { socket ->
                socket.connect(InetSocketAddress(host, tcpPort), 2500)
                socket.soTimeout = 2500
                val writer = PrintWriter(socket.getOutputStream(), true)
                val reader = BufferedReader(InputStreamReader(socket.getInputStream()))
                writer.println("""{"action":"get_config"}""")
                val line = reader.readLine() ?: return@withContext emptyList()
                val json = JSONObject(line)
                val arr = json.optJSONArray("custom_controls") ?: return@withContext emptyList()
                List(arr.length()) { idx ->
                    val o = arr.getJSONObject(idx)
                    CustomStudioControl(
                        id = o.optString("id", "c$idx"),
                        label = o.optString("label", "Btn"),
                        kind = o.optString("kind", "button"),
                        binding = o.optString("binding", "SOUTH_A"),
                        xPct = o.optDouble("x_pct", 50.0).toFloat(),
                        yPct = o.optDouble("y_pct", 50.0).toFloat(),
                        size = o.optDouble("size", 58.0).toFloat(),
                    )
                }
            }
        } catch (_: Exception) {
            emptyList()
        }
    }

    override suspend fun sendInput(packet: InputPacket) = withContext(Dispatchers.IO) {
        if (udpSocket.isClosed || sessionToken == 0) return@withContext
        sequence += 1
        val payload = packet.copy(
            sessionToken = sessionToken,
            playerSlot = playerSlot,
            sequence = sequence,
            timestampMs = (System.currentTimeMillis() and 0xFFFF_FFFFL).toInt(),
        ).encode()
        udpSocket.send(DatagramPacket(payload, payload.size, address, udpPort))
    }

    override suspend fun sendHeartbeat() = withContext(Dispatchers.IO) {
        if (udpSocket.isClosed || sessionToken == 0) return@withContext
        val nowMs = (System.currentTimeMillis() and 0xFFFF_FFFFL).toInt()
        val payload = HeartbeatPacket(
            playerSlot = playerSlot,
            clientTimestampMs = nowMs,
        ).encode()
        udpSocket.send(DatagramPacket(payload, payload.size, address, udpPort))
    }

    override fun receiveFeedback(
        onRumble: (RumblePacket) -> Unit,
        onHeartbeat: (rttMs: Long, targetModeId: Int, targetThemeId: Int, modePushed: Boolean) -> Unit,
    ) {
        val buf = ByteArray(128)
        val packet = DatagramPacket(buf, buf.size)
        try {
            udpSocket.receive(packet)
            val len = packet.length
            if (len >= 4 && buf[0] == VeyraProtocol.MAGIC_V && buf[1] == VeyraProtocol.MAGIC_Y) {
                when (buf[3].toInt() and 0xFF) {
                    VeyraProtocol.PKT_RUMBLE_FEEDBACK -> {
                        RumblePacket.decode(buf, len)?.let(onRumble)
                    }
                    VeyraProtocol.PKT_HEARTBEAT -> {
                        HeartbeatPacket.decode(buf, len)?.let { hb ->
                            val now = (System.currentTimeMillis() and 0xFFFF_FFFFL).toInt()
                            val rtt = (now - hb.clientTimestampMs).toLong().coerceIn(0L, 5000L)
                            onHeartbeat(rtt, hb.targetModeId, hb.targetThemeId, (hb.flags and 1) == 1)
                        }
                    }
                }
            }
        } catch (_: SocketTimeoutException) {
        } catch (_: Exception) {
        }
    }

    override suspend fun disconnect() = withContext(Dispatchers.IO) {
        if (sessionToken != 0 && playerSlot > 0) {
            try {
                Socket().use { socket ->
                    socket.connect(InetSocketAddress(host, tcpPort), 1500)
                    val writer = PrintWriter(socket.getOutputStream(), true)
                    val req = JSONObject()
                        .put("action", "disconnect")
                        .put("player_slot", playerSlot)
                        .put("session_token", sessionToken.toLong() and 0xFFFF_FFFFL)
                    writer.println(req.toString())
                }
            } catch (_: Exception) {
            }
        }
        sessionToken = 0
        playerSlot = 0
        if (!udpSocket.isClosed) udpSocket.close()
    }

    companion object {
        suspend fun discoverServers(
            udpPort: Int = 48150,
            timeoutMs: Int = 1400,
        ): List<DiscoveredServer> = withContext(Dispatchers.IO) {
            val found = linkedMapOf<String, DiscoveredServer>()
            val query = VeyraProtocol.DISCOVERY_QUERY.toByteArray(Charsets.UTF_8)
            DatagramSocket().use { sock ->
                sock.broadcast = true
                sock.soTimeout = 350
                sock.send(DatagramPacket(query, query.size, InetAddress.getByName("255.255.255.255"), udpPort))
                val deadline = System.currentTimeMillis() + timeoutMs
                val buf = ByteArray(512)
                while (System.currentTimeMillis() < deadline) {
                    try {
                        val reply = DatagramPacket(buf, buf.size)
                        sock.receive(reply)
                        val json = JSONObject(String(reply.data, 0, reply.length, Charsets.UTF_8))
                        if (json.optString("service") == "veyra") {
                            val ip = reply.address.hostAddress ?: continue
                            found[ip] = DiscoveredServer(
                                host = ip,
                                name = json.optString("name", "Veyra PC"),
                                udpPort = json.optInt("udp_port", 48150),
                                tcpPort = json.optInt("tcp_port", 48151),
                                version = json.optString("version", "1.0.0"),
                                activeClients = json.optInt("active_clients", 0),
                            )
                        }
                    } catch (_: SocketTimeoutException) {
                    } catch (_: Exception) {
                    }
                }
            }
            found.values.toList()
        }
    }
}
