package com.xdesk.camerashare.a.service

import okhttp3.*
import okio.ByteString
import org.json.JSONObject
import timber.log.Timber
import java.util.concurrent.TimeUnit

data class IceCandidate(
    val candidate: String,
    val sdpMid: String?,
    val sdpMLineIndex: Int?
)

sealed class SignalingMessage {
    data class StreamReady(val fromDeviceId: String) : SignalingMessage()
    data class Answer(val fromDeviceId: String, val sdp: String, val candidates: List<IceCandidate>) : SignalingMessage()
    data class RemoteIceCandidate(val fromDeviceId: String, val candidate: IceCandidate) : SignalingMessage()
    data class StreamStop(val fromDeviceId: String) : SignalingMessage()
    data class Error(val code: Int, val message: String) : SignalingMessage()
}

interface SignalingListener {
    fun onConnected()
    fun onDisconnected()
    fun onMessage(msg: SignalingMessage)
    fun onError(error: String)
}

class SignalingClient(
    private val serverUrl: String = "ws://8.154.33.65:25599",
    private val deviceId: String,
    private val token: String
) {
    private var webSocket: WebSocket? = null
    private val listeners = mutableListOf<SignalingListener>()

    private val client = OkHttpClient.Builder()
        .pingInterval(30, TimeUnit.SECONDS)
        .build()

    fun connect() {
        val request = Request.Builder()
            .url("$serverUrl/ws/signaling")
            .build()

        webSocket = client.newWebSocket(request, object : WebSocketListener() {
            override fun onOpen(ws: WebSocket, response: Response) {
                Timber.d("WebSocket connected")
                // 注册设备
                sendJson(mapOf(
                    "type" to "register",
                    "device_id" to deviceId,
                    "token" to token,
                    "device_info" to mapOf("platform" to "android")
                ))
                listeners.forEach { it.onConnected() }
            }

            override fun onMessage(ws: WebSocket, text: String) {
                handleMessage(text)
            }

            override fun onMessage(ws: WebSocket, bytes: ByteString) {}

            override fun onFailure(ws: WebSocket, t: Throwable, response: Response?) {
                Timber.e(t, "WebSocket failure")
                listeners.forEach { it.onError(t.message ?: "WebSocket failure") }
            }

            override fun onClosed(ws: WebSocket, code: Int, reason: String) {
                Timber.d("WebSocket closed: $code $reason")
                listeners.forEach { it.onDisconnected() }
            }
        })
    }

    fun sendStreamStart(targetDeviceId: String, resolution: String) {
        sendJson(mapOf(
            "type" to "stream_start",
            "target_device_id" to targetDeviceId,
            "stream_type" to "camera",
            "codec" to "h264",
            "resolution" to resolution
        ))
    }

    fun sendStreamStop(targetDeviceId: String) {
        sendJson(mapOf(
            "type" to "stream_stop",
            "target_device_id" to targetDeviceId
        ))
    }

    fun sendOffer(targetDeviceId: String, sdp: String, candidates: List<IceCandidate>) {
        sendJson(mapOf(
            "type" to "offer",
            "target_device_id" to targetDeviceId,
            "sdp" to sdp,
            "ice_candidates" to candidates.map {
                mapOf(
                    "candidate" to it.candidate,
                    "sdp_mid" to it.sdpMid,
                    "sdp_m_line_index" to it.sdpMLineIndex
                )
            }
        ))
    }

    fun sendIceCandidate(targetDeviceId: String, candidate: IceCandidate) {
        sendJson(mapOf(
            "type" to "ice_candidate",
            "target_device_id" to targetDeviceId,
            "candidate" to mapOf(
                "candidate" to candidate.candidate,
                "sdp_mid" to candidate.sdpMid,
                "sdp_m_line_index" to candidate.sdpMLineIndex
            )
        ))
    }

    fun disconnect() {
        webSocket?.close(1000, "Normal closure")
        webSocket = null
    }

    fun addListener(listener: SignalingListener) = listeners.add(listener)
    fun removeListener(listener: SignalingListener) = listeners.remove(listener)

    private fun handleMessage(text: String) {
        try {
            val json = JSONObject(text)
            val type = json.getString("type")

            val msg: SignalingMessage? = when (type) {
                "stream_ready" -> SignalingMessage.StreamReady(
                    fromDeviceId = json.getString("from_device_id")
                )
                "answer" -> SignalingMessage.Answer(
                    fromDeviceId = json.getString("from_device_id"),
                    sdp = json.getString("sdp"),
                    candidates = parseCandidates(json)
                )
                "ice_candidate" -> {
                    val c = json.getJSONObject("candidate")
                    SignalingMessage.RemoteIceCandidate(
                        fromDeviceId = json.getString("from_device_id"),
                        candidate = IceCandidate(
                            candidate = c.getString("candidate"),
                            sdpMid = c.optString("sdp_mid").takeIf { it.isNotEmpty() },
                            sdpMLineIndex = c.optInt("sdp_m_line_index").takeIf { it >= 0 }
                        )
                    )
                }
                "stream_stop" -> SignalingMessage.StreamStop(
                    fromDeviceId = json.getString("from_device_id")
                )
                "error" -> SignalingMessage.Error(
                    code = json.getInt("code"),
                    message = json.getString("message")
                )
                else -> null
            }

            msg?.let { m -> listeners.forEach { it.onMessage(m) } }
        } catch (e: Exception) {
            Timber.e(e, "Failed to parse message: $text")
        }
    }

    private fun parseCandidates(json: JSONObject): List<IceCandidate> {
        val array = json.optJSONArray("ice_candidates") ?: return emptyList()
        return (0 until array.length()).map { i ->
            val c = array.getJSONObject(i)
            IceCandidate(
                candidate = c.getString("candidate"),
                sdpMid = c.optString("sdp_mid").takeIf { it.isNotEmpty() },
                sdpMLineIndex = c.optInt("sdp_m_line_index").takeIf { it >= 0 }
            )
        }
    }

    private fun sendJson(data: Map<String, Any?>) {
        try {
            val json = JSONObject(data).toString()
            webSocket?.send(json)
        } catch (e: Exception) {
            Timber.e(e, "Failed to send message")
        }
    }
}
