package com.xdesk.camerashare.b.vm

import android.app.Application
import android.hardware.camera2.CameraCharacteristics
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.xdesk.camerashare.b.service.*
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

data class ReceiveCameraUiState(
    val receiveState: ReceiveState = ReceiveState.IDLE,
    val currentFacing: Int = CameraCharacteristics.LENS_FACING_BACK,
    val isXposedActive: Boolean = false,
    val error: String? = null
)

class ReceiveCameraViewModel(application: Application) : AndroidViewModel(application) {

    private val serverUrl = "ws://your-xdesk-server.com"  // TODO: 从配置读取

    private lateinit var signalingClient: SignalingClient
    private lateinit var webRTCClient: WebRTCClient

    private val _uiState = MutableStateFlow(ReceiveCameraUiState())
    val uiState: StateFlow<ReceiveCameraUiState> = _uiState

    private val _devices = MutableStateFlow<List<Device>>(emptyList())
    val devices: StateFlow<List<Device>> = _devices

    fun init(deviceId: String, token: String) {
        // 检测 Xposed 是否激活
        val xposedActive = isXposedActive()
        _uiState.value = _uiState.value.copy(isXposedActive = xposedActive)

        signalingClient = SignalingClient(serverUrl, deviceId, token)
        webRTCClient = WebRTCClient(getApplication(), signalingClient)

        signalingClient.connect()

        viewModelScope.launch {
            webRTCClient.receiveState.collectLatest { state ->
                _uiState.value = _uiState.value.copy(receiveState = state)
            }
        }
    }

    fun startReceiving(senderDeviceId: String) {
        if (!_uiState.value.isXposedActive) {
            _uiState.value = _uiState.value.copy(
                error = "Xposed 模块未激活，请在 Xposed 中启用本模块后重启手机"
            )
            return
        }
        webRTCClient.startReceiving(senderDeviceId)
        Timber.d("Started receiving from $senderDeviceId")
    }

    fun stopReceiving() {
        webRTCClient.stopReceiving()
        Timber.d("Stopped receiving")
    }

    fun switchCamera() {
        val newFacing = if (_uiState.value.currentFacing == CameraCharacteristics.LENS_FACING_BACK)
            CameraCharacteristics.LENS_FACING_FRONT
        else
            CameraCharacteristics.LENS_FACING_BACK
        _uiState.value = _uiState.value.copy(currentFacing = newFacing)
        VirtualCamera.setActiveFacing(newFacing)
    }

    fun clearError() {
        _uiState.value = _uiState.value.copy(error = null)
    }

    // 检测 Xposed 是否已激活
    private fun isXposedActive(): Boolean {
        return try {
            Class.forName("de.robv.android.xposed.XposedBridge")
            true
        } catch (e: ClassNotFoundException) {
            false
        }
    }

    override fun onCleared() {
        super.onCleared()
        stopReceiving()
        signalingClient.disconnect()
        webRTCClient.release()
    }
}
