package com.xdesk.camerashare.a.service

import android.content.Context
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.webrtc.*
import timber.log.Timber

enum class StreamState {
    IDLE, CONNECTING, STREAMING, STOPPED, FAILED
}

class WebRTCClient(
    private val context: Context,
    private val signalingClient: SignalingClient,
    private val eglBase: EglBase = EglBase.create()
) {
    private var peerConnectionFactory: PeerConnectionFactory? = null
    private var peerConnection: PeerConnection? = null
    private var localVideoSource: VideoSource? = null
    private var localVideoTrack: VideoTrack? = null
    private var localAudioSource: AudioSource? = null
    private var localAudioTrack: AudioTrack? = null
    private var videoCapturerSurface: SurfaceTextureHelper? = null

    private val pendingCandidates = mutableListOf<IceCandidate>()
    private var targetDeviceId: String? = null

    private val _streamState = MutableStateFlow(StreamState.IDLE)
    val streamState: StateFlow<StreamState> = _streamState

    init {
        initPeerConnectionFactory()
        setupSignalingListeners()
    }

    private fun initPeerConnectionFactory() {
        PeerConnectionFactory.initialize(
            PeerConnectionFactory.InitializationOptions.builder(context)
                .createInitializationOptions()
        )

        val encoderFactory = DefaultVideoEncoderFactory(
            eglBase.eglBaseContext, true, true
        )
        val decoderFactory = DefaultVideoDecoderFactory(eglBase.eglBaseContext)

        peerConnectionFactory = PeerConnectionFactory.builder()
            .setVideoEncoderFactory(encoderFactory)
            .setVideoDecoderFactory(decoderFactory)
            .createPeerConnectionFactory()

        Timber.d("PeerConnectionFactory initialized")
    }

    // 发起流共享到目标设备
    fun startStream(targetDeviceId: String, resolution: Resolution) {
        this.targetDeviceId = targetDeviceId
        _streamState.value = StreamState.CONNECTING

        // 通知 B端准备接收
        signalingClient.sendStreamStart(
            targetDeviceId = targetDeviceId,
            resolution = "${resolution.width}x${resolution.height}"
        )
        Timber.d("StreamStart sent to $targetDeviceId")
    }

    // B端发送 StreamReady 后，创建 Offer
    private fun createOffer(targetDeviceId: String) {
        val rtcConfig = PeerConnection.RTCConfiguration(getIceServers()).apply {
            sdpSemantics = PeerConnection.SdpSemantics.UNIFIED_PLAN
            continualGatheringPolicy = PeerConnection.ContinualGatheringPolicy.GATHER_CONTINUALLY
        }

        peerConnection = peerConnectionFactory?.createPeerConnection(
            rtcConfig,
            object : PeerConnection.Observer {
                override fun onIceCandidate(candidate: IceCandidate) {
                    Timber.d("New ICE candidate: ${candidate.sdp}")
                    signalingClient.sendIceCandidate(
                        targetDeviceId,
                        com.xdesk.camerashare.a.service.IceCandidate(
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
                            _streamState.value = StreamState.STREAMING
                        }
                        PeerConnection.PeerConnectionState.FAILED,
                        PeerConnection.PeerConnectionState.DISCONNECTED -> {
                            _streamState.value = StreamState.FAILED
                        }
                        else -> {}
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
                override fun onAddTrack(receiver: RtpReceiver?, streams: Array<out MediaStream>?) {}
            }
        )

        // 创建摄像头视频轨道（使用 VideoSource + 外部 YUV 帧注入）
        setupVideoTrack()

        // 创建 Offer
        peerConnection?.createOffer(object : SdpObserver {
            override fun onCreateSuccess(sdp: SessionDescription) {
                peerConnection?.setLocalDescription(object : SdpObserver {
                    override fun onSetSuccess() {
                        Timber.d("Local description set, sending offer")
                        signalingClient.sendOffer(
                            targetDeviceId = targetDeviceId,
                            sdp = sdp.description,
                            candidates = pendingCandidates
                        )
                    }
                    override fun onSetFailure(error: String?) {
                        Timber.e("Set local description failed: $error")
                    }
                    override fun onCreateSuccess(sdp: SessionDescription?) {}
                    override fun onCreateFailure(error: String?) {}
                }, sdp)
            }
            override fun onCreateFailure(error: String?) {
                Timber.e("Create offer failed: $error")
                _streamState.value = StreamState.FAILED
            }
            override fun onSetSuccess() {}
            override fun onSetFailure(error: String?) {}
        }, MediaConstraints())
    }

    // 处理 B端的 Answer
    private fun handleAnswer(sdp: String, candidates: List<com.xdesk.camerashare.a.service.IceCandidate>) {
        val remoteDesc = SessionDescription(SessionDescription.Type.ANSWER, sdp)
        peerConnection?.setRemoteDescription(object : SdpObserver {
            override fun onSetSuccess() {
                Timber.d("Remote description set")
                // 添加远端 ICE candidates
                candidates.forEach { addRemoteCandidate(it) }
            }
            override fun onSetFailure(error: String?) {
                Timber.e("Set remote description failed: $error")
            }
            override fun onCreateSuccess(sdp: SessionDescription?) {}
            override fun onCreateFailure(error: String?) {}
        }, remoteDesc)
    }

    private fun addRemoteCandidate(candidate: com.xdesk.camerashare.a.service.IceCandidate) {
        peerConnection?.addIceCandidate(
            IceCandidate(
                candidate.sdpMid,
                candidate.sdpMLineIndex ?: 0,
                candidate.candidate
            )
        )
    }

    // 注入 YUV 帧到 WebRTC 视频轨道
    fun feedFrame(frame: CameraFrame) {
        videoCapturerSurface?.let { helper ->
            // 通过 NV21Buffer 将帧数据送入 WebRTC
            val nv21Buffer = NV21Buffer(frame.data, frame.width, frame.height, null)
            val videoFrame = VideoFrame(nv21Buffer, 0, frame.timestamp * 1_000_000)
            localVideoSource?.capturerObserver?.onFrameCaptured(videoFrame)
            videoFrame.release()
        }
    }

    private fun setupVideoTrack() {
        val factory = peerConnectionFactory ?: return
        localVideoSource = factory.createVideoSource(false)
        localVideoTrack = factory.createVideoTrack("video0", localVideoSource)
        peerConnection?.addTrack(localVideoTrack, listOf("stream0"))
    }

    private fun setupSignalingListeners() {
        signalingClient.addListener(object : SignalingListener {
            override fun onConnected() {
                Timber.d("Signaling connected")
            }

            override fun onDisconnected() {
                Timber.d("Signaling disconnected")
                _streamState.value = StreamState.STOPPED
            }

            override fun onMessage(msg: SignalingMessage) {
                when (msg) {
                    is SignalingMessage.StreamReady -> {
                        Timber.d("B端已准备接收，创建Offer")
                        createOffer(msg.fromDeviceId)
                    }
                    is SignalingMessage.Answer -> {
                        handleAnswer(msg.sdp, msg.candidates)
                    }
                    is SignalingMessage.RemoteIceCandidate -> {
                        addRemoteCandidate(msg.candidate)
                    }
                    is SignalingMessage.StreamStop -> {
                        Timber.d("B端停止接收")
                        stopStream()
                    }
                    is SignalingMessage.Error -> {
                        Timber.e("Signaling error ${msg.code}: ${msg.message}")
                        _streamState.value = StreamState.FAILED
                    }
                }
            }

            override fun onError(error: String) {
                Timber.e("Signaling error: $error")
                _streamState.value = StreamState.FAILED
            }
        })
    }

    fun stopStream() {
        targetDeviceId?.let { signalingClient.sendStreamStop(it) }
        peerConnection?.close()
        peerConnection = null
        localVideoTrack?.dispose()
        localVideoSource?.dispose()
        _streamState.value = StreamState.STOPPED
        Timber.d("Stream stopped")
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
        stopStream()
        peerConnectionFactory?.dispose()
        eglBase.release()
    }
}
