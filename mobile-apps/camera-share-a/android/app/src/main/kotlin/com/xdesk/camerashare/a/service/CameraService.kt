package com.xdesk.camerashare.a.service

import android.content.Context
import android.graphics.ImageFormat
import android.hardware.camera2.*
import android.media.ImageReader
import android.os.Handler
import android.os.HandlerThread
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import timber.log.Timber

enum class Resolution(val width: Int, val height: Int) {
    VGA(640, 480),
    HD(1280, 720)
}

data class CameraFrame(
    val data: ByteArray,
    val width: Int,
    val height: Int,
    val format: Int = ImageFormat.NV21,
    val timestamp: Long = System.currentTimeMillis()
)

interface CameraFrameListener {
    fun onFrameAvailable(frame: CameraFrame)
    fun onError(error: String)
}

class CameraService(private val context: Context) {

    private val cameraManager = context.getSystemService(Context.CAMERA_SERVICE) as CameraManager
    private val cameraThread = HandlerThread("CameraThread").apply { start() }
    private val cameraHandler = Handler(cameraThread.looper)

    private var cameraDevice: CameraDevice? = null
    private var captureSession: CameraCaptureSession? = null
    private var imageReader: ImageReader? = null

    private var currentResolution = Resolution.VGA
    private val listeners = mutableListOf<CameraFrameListener>()

    private val _isCapturing = MutableStateFlow(false)
    val isCapturing: StateFlow<Boolean> = _isCapturing

    // 获取可用摄像头列表（返回 LENS_FACING 值：0=后摄, 1=前摄）
    fun getAvailableCameras(): List<Int> {
        return cameraManager.cameraIdList.mapNotNull { id ->
            val characteristics = cameraManager.getCameraCharacteristics(id)
            characteristics.get(CameraCharacteristics.LENS_FACING)
        }
    }

    // 启动摄像头采集
    fun startCapture(cameraFacing: Int = CameraCharacteristics.LENS_FACING_BACK, resolution: Resolution = Resolution.VGA) {
        currentResolution = resolution

        val cameraIdStr = getCameraIdByFacing(cameraFacing)
            ?: run {
                listeners.forEach { it.onError("Camera not found for facing $cameraFacing") }
                return
            }

        // 创建 ImageReader
        imageReader = ImageReader.newInstance(
            resolution.width,
            resolution.height,
            ImageFormat.YUV_420_888,
            2
        ).apply {
            setOnImageAvailableListener({ reader ->
                val image = reader.acquireLatestImage() ?: return@setOnImageAvailableListener
                try {
                    // 将 YUV_420_888 转为 NV21
                    val nv21 = yuv420888ToNv21(image)
                    val frame = CameraFrame(
                        data = nv21,
                        width = resolution.width,
                        height = resolution.height,
                        timestamp = image.timestamp / 1_000_000
                    )
                    listeners.forEach { it.onFrameAvailable(frame) }
                } finally {
                    image.close()
                }
            }, cameraHandler)
        }

        openCamera(cameraIdStr)
    }

    // 停止采集
    fun stopCapture() {
        captureSession?.close()
        captureSession = null
        cameraDevice?.close()
        cameraDevice = null
        imageReader?.close()
        imageReader = null
        _isCapturing.value = false
        Timber.d("Camera capture stopped")
    }

    // 切换摄像头
    fun switchCamera(cameraFacing: Int) {
        stopCapture()
        startCapture(cameraFacing, currentResolution)
    }

    fun addFrameListener(listener: CameraFrameListener) = listeners.add(listener)
    fun removeFrameListener(listener: CameraFrameListener) = listeners.remove(listener)

    // 私有方法

    private fun getCameraIdByFacing(facing: Int): String? {
        return cameraManager.cameraIdList.firstOrNull { id ->
            val ch = cameraManager.getCameraCharacteristics(id)
            ch.get(CameraCharacteristics.LENS_FACING) == facing
        }
    }

    private fun openCamera(cameraId: String) {
        try {
            cameraManager.openCamera(cameraId, object : CameraDevice.StateCallback() {
                override fun onOpened(device: CameraDevice) {
                    Timber.d("Camera opened: $cameraId")
                    cameraDevice = device
                    createCaptureSession()
                }

                override fun onDisconnected(device: CameraDevice) {
                    Timber.w("Camera disconnected")
                    device.close()
                    listeners.forEach { it.onError("Camera disconnected") }
                }

                override fun onError(device: CameraDevice, error: Int) {
                    Timber.e("Camera error: $error")
                    device.close()
                    listeners.forEach { it.onError("Camera error: $error") }
                }
            }, cameraHandler)
        } catch (e: SecurityException) {
            Timber.e(e, "Camera permission denied")
            listeners.forEach { it.onError("Camera permission denied") }
        }
    }

    private fun createCaptureSession() {
        val device = cameraDevice ?: return
        val reader = imageReader ?: return

        device.createCaptureSession(
            listOf(reader.surface),
            object : CameraCaptureSession.StateCallback() {
                override fun onConfigured(session: CameraCaptureSession) {
                    captureSession = session
                    val request = device.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW).apply {
                        addTarget(reader.surface)
                        set(CaptureRequest.CONTROL_AE_MODE, CaptureRequest.CONTROL_AE_MODE_AUTO)
                        set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_VIDEO)
                    }.build()
                    session.setRepeatingRequest(request, null, cameraHandler)
                    _isCapturing.value = true
                    Timber.d("Capture session configured")
                }

                override fun onConfigureFailed(session: CameraCaptureSession) {
                    Timber.e("Capture session config failed")
                    listeners.forEach { it.onError("Session config failed") }
                }
            },
            cameraHandler
        )
    }

    private fun yuv420888ToNv21(image: android.media.Image): ByteArray {
        val width = image.width
        val height = image.height
        val yPlane = image.planes[0]
        val uPlane = image.planes[1]
        val vPlane = image.planes[2]

        val yBuffer = yPlane.buffer
        val uBuffer = uPlane.buffer
        val vBuffer = vPlane.buffer

        val nv21 = ByteArray(width * height * 3 / 2)

        // Y 分量
        val ySize = yBuffer.remaining()
        yBuffer.get(nv21, 0, ySize)

        // VU 交叉排列（NV21格式）
        val uvOffset = ySize
        var pos = uvOffset
        val vSize = vBuffer.remaining()
        val uSize = uBuffer.remaining()
        val uvSize = minOf(vSize, uSize)

        for (i in 0 until uvSize) {
            if (pos >= nv21.size) break
            nv21[pos++] = vBuffer.get(i)
            if (pos < nv21.size) nv21[pos++] = uBuffer.get(i)
        }

        return nv21
    }

    fun release() {
        stopCapture()
        cameraThread.quitSafely()
        try { cameraThread.join() } catch (e: InterruptedException) { }
    }
}
