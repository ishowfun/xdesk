package com.xdesk.camerashare.a.vm

import android.app.Application
import android.hardware.camera2.CameraCharacteristics
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.xdesk.camerashare.a.service.*
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch
import timber.log.Timber

data class Device(
    val deviceId: String,
    val deviceName: String,
    val platform: String,
    val online: Boolean
)

data class ShareCameraUiState(
    val streamState: StreamState = StreamState.IDLE,
    val selectedResolution: Resolution = Resolution.VGA,
    val bitrateStats: BitrateStats = BitrateStats(500, 0, 0f, 30),
    val currentCamera: Int = CameraCharacteristics.LENS_FACING_BACK,
    val error: String? = null
)

class ShareCameraViewModel(application: Application) : AndroidViewModel(application) {

    private val serverUrl = "ws://your-xdesk-server.com"  // TODO: 从配置读取

    private lateinit var cameraService: CameraService
    private lateinit var encoderService: EncoderService
    private lateinit var signalingClient: SignalingClient
    private lateinit var webRTCClient: WebRTCClient

    private val _uiState = MutableStateFlow(ShareCameraUiState())
    val uiState: StateFlow<ShareCameraUiState> = _uiState

    private val _devices = MutableStateFlow<List<Device>>(emptyList())
    val devices: StateFlow<List<Device>> = _devices

    private var targetDeviceId: String? = null

    fun init(deviceId: String, token: String) {
        cameraService = CameraService(getApplication())
        encoderService = EncoderService()

        signalingClient = SignalingClient(serverUrl, deviceId, token)
        webRTCClient = WebRTCClient(getApplication(), signalingClient)

        // 连接信令
        signalingClient.connect()

        // 监听 WebRTC 状态
        viewModelScope.launch {
            webRTCClient.streamState.collectLatest { state ->
                _uiState.value = _uiState.value.copy(streamState = state)
            }
        }

        // 监听编码器码率
        viewModelScope.launch {
            encoderService.bitrateStats.collectLatest { stats ->
                _uiState.value = _uiState.value.copy(bitrateStats = stats)
            }
        }

        // 注册摄像头帧监听
        cameraService.addFrameListener(object : CameraFrameListener {
            override fun onFrameAvailable(frame: CameraFrame) {
                encoderService.encode(frame)
                webRTCClient.feedFrame(frame)
            }
            override fun onError(error: String) {
                Timber.e("Camera error: $error")
                _uiState.value = _uiState.value.copy(error = error)
            }
        })

        // 注册编码器监听（用于统计）
        encoderService.addListener(object : EncodedDataListener {
            override fun onEncodedData(data: ByteArray, timestamp: Long, isKeyFrame: Boolean) {
                // WebRTC 通过 feedFrame 直接处理帧数据
            }
            override fun onError(error: String) {
                Timber.e("Encoder error: $error")
                _uiState.value = _uiState.value.copy(error = error)
            }
        })
    }

    fun startSharing(deviceId: String) {
        targetDeviceId = deviceId
        val resolution = _uiState.value.selectedResolution

        // 启动编码器
        encoderService.start()

        // 启动摄像头
        cameraService.startCapture(
            cameraFacing = _uiState.value.currentCamera,
            resolution = resolution
        )

        // 启动 WebRTC 推流
        webRTCClient.startStream(deviceId, resolution)

        Timber.d("Sharing started to device $deviceId")
    }

    fun stopSharing() {
        cameraService.stopCapture()
        encoderService.stop()
        webRTCClient.stopStream()
        Timber.d("Sharing stopped")
    }

    fun switchCamera() {
        val newCamera = if (_uiState.value.currentCamera == CameraCharacteristics.LENS_FACING_BACK) {
            CameraCharacteristics.LENS_FACING_FRONT
        } else {
            CameraCharacteristics.LENS_FACING_BACK
        }
        _uiState.value = _uiState.value.copy(currentCamera = newCamera)
        cameraService.switchCamera(newCamera)
    }

    fun setResolution(resolution: Resolution) {
        _uiState.value = _uiState.value.copy(selectedResolution = resolution)
    }

    fun clearError() {
        _uiState.value = _uiState.value.copy(error = null)
    }

    override fun onCleared() {
        super.onCleared()
        stopSharing()
        signalingClient.disconnect()
        webRTCClient.release()
        cameraService.release()
    }
}
