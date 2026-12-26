package com.veyra.app.networking

import com.veyra.app.protocol.InputPacket
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.BufferedReader
import java.io.InputStreamReader
import java.io.PrintWriter
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.Socket

class VeyraClient(
    private val host: String,
    private val udpPort: Int = 48150,
    private val tcpPort: Int = 48151,
) {
    private val udpSocket = DatagramSocket()
    private val address: InetAddress by lazy { InetAddress.getByName(host) }
    private var sequence: Int = 0

    suspend fun pair(displayName: String, pin: String, transport: String = "wifi"): String =
        withContext(Dispatchers.IO) {
            Socket(host, tcpPort).use { socket ->
                val writer = PrintWriter(socket.getOutputStream(), true)
                val reader = BufferedReader(InputStreamReader(socket.getInputStream()))
                writer.println(
                    """{"display_name":"$displayName","pin":"$pin","transport":"$transport"}"""
                )
                reader.readLine() ?: """{"ok":false,"error":"empty response"}"""
            }
        }

    suspend fun sendInput(packet: InputPacket) = withContext(Dispatchers.IO) {
        sequence += 1
        val payload = packet.copy(
            sequence = sequence,
            timestampMs = (System.currentTimeMillis() and 0xFFFF_FFFFL).toInt(),
        ).encode()
        val datagram = DatagramPacket(payload, payload.size, address, udpPort)
        udpSocket.send(datagram)
    }

    fun close() {
        udpSocket.close()
    }
}
