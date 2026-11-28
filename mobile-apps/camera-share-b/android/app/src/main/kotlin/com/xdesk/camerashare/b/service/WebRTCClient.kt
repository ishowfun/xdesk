package com.xdesk.camerashare.b.service

import android.content.Context
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.webrtc.*
import timber.log.Timber

enum class ReceiveState {
    IDLE, WAITING, CONNECTING, RECEIVING, STOPPED, FAILED
}

class WebRTCClient(
    private val context: Context,
    private val signalingClient: SignalingClient,
    private val eglBase: EglBase = EglBase.create()
) {
    private var peerConnectionFactory: PeerConnectionFactory? = null
    private var peerConnection: PeerConnection? = null

    private var senderDeviceId: String? = null

    private val _receiveState = MutableStateFlow(ReceiveState.IDLE)
    val receiveState: StateFlow<ReceiveState> = _receiveState

    init {
        initPeerConnectionFactory()
        setupSignalingListeners()
    }

    private fun initPeerConnectionFactory() {
        PeerConnectionFactory.initialize(
            PeerConnectionFactory.InitializationOptions.builder(context)
                .createInitializationOptions()
        )

        val encoderFactory = DefaultVideoEncoderFactory(eglBase.eglBaseContext, true, true)
        val decoderFactory = DefaultVideoDecoderFactory(eglBase.eglBaseContext)

        peerConnectionFactory = PeerConnectionFactory.builder()
            .setVideoEncoderFactory(encoderFactory)
            .setVideoDecoderFactory(decoderFactory)
            .createPeerConnectionFactory()
    }

    // 告知对端准备接收
    fun startReceiving(senderDeviceId: String) {
        this.senderDeviceId = senderDeviceId
        _receiveState.value = ReceiveState.WAITING
        // 实际 StreamReady 在收到 StreamStart 后发送
        Timber.d("Waiting for stream from $senderDeviceId")
    }

    // 处理收到的 Offer，生成 Answer
    private fun handleOffer(
        fromDeviceId: String,
        sdp: String,
        remoteCandidates: List<IceCandidate>
    ) {
        _receiveState.value = ReceiveState.CONNECTING

        val rtcConfig = PeerConnection.RTCConfiguration(getIceServers()).apply {
            sdpSemantics = PeerConnection.SdpSemantics.UNIFIED_PLAN
        }

        peerConnection = peerConnectionFactory?.createPeerConnection(
            rtcConfig,
            object : PeerConnection.Observer {
                override fun onIceCandidate(candidate: IceCandidate) {
                    signalingClient.sendIceCandidate(
                        fromDeviceId,
                        com.xdesk.camerashare.b.service.IceCandidate(
                            candidate = candidate.sdp,
                            sdpMid = candidate.sdpMid,
                            sdpMLineIndex = candidate.sdpMLineIndex
                        )
                    )
                }

                override fun onConnectionChange(state: PeerConnection.PeerConnectionState) {
                    Timber.d("Connection state: $state")
                    when (state) {
                        PeerConnection.PeerConnectionState.CONNECTED -> {
                            _receiveState.value = ReceiveState.RECEIVING
                            VirtualCamera.start()
                            CameraInterceptor.isActive = true
                        }
                        PeerConnection.PeerConnectionState.FAILED,
                        PeerConnection.PeerConnectionState.DISCONNECTED -> {
                            _receiveState.value = ReceiveState.FAILED
                            CameraInterceptor.isActive = false
                        }
                        else -> {}
                    }
                }

                override fun onAddTrack(receiver: RtpReceiver?, streams: Array<out MediaStream>?) {
                    // 接收到远端视频轨道
                    val videoTrack = receiver?.track() as? VideoTrack ?: return
                    videoTrack.addSink { frame ->
                        // 将 WebRTC 视频帧转为 YUV 并存入 VirtualCamera
                        val buffer = frame.buffer.toI420()
                        buffer?.let {
                            val yuv = i420ToNV21(it, frame.rotatedWidth, frame.rotatedHeight)
                            VirtualCamera.writeFrame(
                                DecodedFrame(
                                    data = yuv,
                                    width = frame.rotatedWidth,
                                    height = frame.rotatedHeight,
                                    timestamp = frame.timestampNs / 1_000_000
                                )
                            )
                            it.release()
                        }
                    }
                }

                override fun onSignalingChange(state: PeerConnection.SignalingState?) {}
                override fun onIceConnectionChange(state: PeerConnection.IceConnectionState?) {}
                override fun onIceConnectionReceivingChange(receiving: Boolean) {}
                override fun onIceGatheringChange(state: PeerConnection.IceGatheringState?) {}
                override fun onIceCandidatesRemoved(candidates: Array<out IceCandidate>?) {}
                override fun onAddStream(stream: MediaStream?) {}
                override fun onRemoveStream(stream: MediaStream?) {}
                override fun onDataChannel(dc: DataChannel?) {}
                override fun onRenegotiationNeeded() {}
            }
        )

        // 设置远端 SDP
        val remoteDesc = SessionDescription(SessionDescription.Type.OFFER, sdp)
        peerConnection?.setRemoteDescription(object : SdpObserver {
            override fun onSetSuccess() {
                // 添加远端 candidates
                remoteCandidates.forEach { addRemoteCandidate(it) }

                // 创建 Answer
                peerConnection?.createAnswer(object : SdpObserver {
                    override fun onCreateSuccess(answerSdp: SessionDescription) {
                        peerConnection?.setLocalDescription(object : SdpObserver {
                            override fun onSetSuccess() {
                                signalingClient.sendAnswer(
                                    targetDeviceId = fromDeviceId,
                                    sdp = answerSdp.description,
                                    candidates = emptyList()
                                )
                            }
                            override fun onSetFailure(error: String?) { Timber.e("Set local desc failed: $error") }
                            override fun onCreateSuccess(sdp: SessionDescription?) {}
                            override fun onCreateFailure(error: String?) {}
                        }, answerSdp)
                    }
                    override fun onCreateFailure(error: String?) { Timber.e("Create answer failed: $error") }
                    override fun onSetSuccess() {}
                    override fun onSetFailure(error: String?) {}
                }, MediaConstraints())
            }
            override fun onSetFailure(error: String?) { Timber.e("Set remote desc failed: $error") }
            override fun onCreateSuccess(sdp: SessionDescription?) {}
            override fun onCreateFailure(error: String?) {}
        }, remoteDesc)
    }

    private fun addRemoteCandidate(candidate: IceCandidate) {
        peerConnection?.addIceCandidate(
            org.webrtc.IceCandidate(
                candidate.sdpMid,
                candidate.sdpMLineIndex ?: 0,
                candidate.candidate
            )
        )
    }

    fun stopReceiving() {
        CameraInterceptor.isActive = false
        VirtualCamera.stop()
        peerConnection?.close()
        peerConnection = null
        _receiveState.value = ReceiveState.STOPPED
        Timber.d("Receiving stopped")
    }

    private fun setupSignalingListeners() {
        signalingClient.addListener(object : SignalingListener {
            override fun onConnected() { Timber.d("Signaling connected") }
            override fun onDisconnected() {
                _receiveState.value = ReceiveState.STOPPED
            }
            override fun onMessage(msg: SignalingMessage) {
                when (msg) {
                    is SignalingMessage.StreamStart -> {
                        Timber.d("StreamStart from ${msg.fromDeviceId}")
                        // 解析分辨率
                        val parts = msg.resolution.split("x")
                        if (parts.size == 2) {
                            val w = parts[0].toIntOrNull() ?: 640
                            val h = parts[1].toIntOrNull() ?: 480
                        }
                        // 告知 A端 B端已准备好
                        signalingClient.sendStreamReady(msg.fromDeviceId)
                    }
                    is SignalingMessage.Offer -> {
                        handleOffer(msg.fromDeviceId, msg.sdp, msg.candidates)
                    }
                    is SignalingMessage.RemoteIceCandidate -> {
                        addRemoteCandidate(msg.candidate)
                    }
                    is SignalingMessage.StreamStop -> {
                        Timber.d("StreamStop from ${msg.fromDeviceId}")
                        stopReceiving()
                    }
                    is SignalingMessage.Error -> {
                        Timber.e("Signaling error ${msg.code}: ${msg.message}")
                        _receiveState.value = ReceiveState.FAILED
                    }
                }
            }
            override fun onError(error: String) {
                Timber.e("Signaling error: $error")
                _receiveState.value = ReceiveState.FAILED
            }
        })
    }

    // I420 转 NV21
    private fun i420ToNV21(buffer: VideoFrame.I420Buffer, width: Int, height: Int): ByteArray {
        val nv21 = ByteArray(width * height * 3 / 2)
        val ySize = width * height

        // 复制 Y 分量
        val yBuffer = buffer.dataY
        yBuffer.get(nv21, 0, ySize)

        // VU 交叉排列
        val uBuffer = buffer.dataU
        val vBuffer = buffer.dataV
        val uvSize = ySize / 4

        for (i in 0 until uvSize) {
            val uvPos = ySize + i * 2
            if (uvPos + 1 >= nv21.size) break
            nv21[uvPos] = vBuffer.get(i)
            nv21[uvPos + 1] = uBuffer.get(i)
        }

        return nv21
    }

    private fun getIceServers(): List<PeerConnection.IceServer> {
        return listOf(
            PeerConnection.IceServer.builder("stun:your-xdesk-server.com:3478").createIceServer(),
            PeerConnection.IceServer.builder("turn:your-xdesk-server.com:3478")
                .setUsername("xdesk")
                .setPassword("xdesk_turn_password")
                .createIceServer()
        )
    }

    fun release() {
        stopReceiving()
        peerConnectionFactory?.dispose()
        eglBase.release()
    }
}
